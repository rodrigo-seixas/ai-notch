//! Laço comum dos provedores (spec 003, generalizado na spec 005).
//!
//! Um provedor por vez, na ordem Claude, Codex e Grok (spec 012), cada um com a própria regra
//! de 5 minutos, o próprio arquivo de estado (`providers/<id>.json`) e o
//! próprio log de tentativas (`<id>-tentativas.log`). Como o laço é
//! sequencial, nunca há duas leituras do Codex ao mesmo tempo (FR-006).

use std::collections::HashMap;
use std::future::Future;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tokio::sync::Notify;

use crate::claude::client::now_ms;
use crate::provider::{self, Outcome, ProviderMachine, ProviderSnapshot, ProviderStatus};
use crate::settings_window::SETTINGS_LABEL;
use crate::{claude, codex, copilot, gemini, grok};

pub const CHANGED_EVENT: &str = "provider://changed";
/// Ordem dos anéis, do card e das Configurações (FR-014, FR-016).
pub const ORDER: [&str; 5] = [
    claude::PROVIDER_ID,
    codex::PROVIDER_ID,
    grok::PROVIDER_ID,
    copilot::PROVIDER_ID,
    gemini::PROVIDER_ID,
];
/// O laço acorda a cada 30 s para perceber a volta da suspensão.
const TICK: Duration = Duration::from_secs(30);
const LOG_MAX_BYTES: u64 = 64 * 1024;

pub struct ProviderRuntime {
    pub machine: ProviderMachine,
    id: &'static str,
    dir: Option<PathBuf>,
    /// Último resultado registrado: resultados sem consulta (sem login, sem
    /// o programa) só gravam e registram quando mudam.
    last_logged: Option<String>,
}

impl ProviderRuntime {
    pub fn new(id: &'static str, dir: Option<PathBuf>) -> Self {
        let saved = dir
            .as_ref()
            .map(|d| provider::load_saved(&d.join(format!("{id}.json"))))
            .unwrap_or_default();
        Self {
            machine: ProviderMachine::new(id, saved),
            id,
            dir,
            last_logged: None,
        }
    }

    fn save(&self) {
        let Some(dir) = &self.dir else { return };
        let path = dir.join(format!("{}.json", self.id));
        if let Err(error) = provider::store_saved(&path, &self.machine.saved()) {
            eprintln!(
                "AI Notch: não foi possível guardar o estado ({}: {error})",
                self.id
            );
        }
    }

    /// Log local de tentativas: só horário, resultado e um código curto.
    /// Nunca token, resposta, mensagem do provedor ou dado da conta.
    fn log_attempt(&self, now: i64, line: &str) {
        let Some(dir) = &self.dir else { return };
        let _ = std::fs::create_dir_all(dir);
        let path = dir.join(format!("{}-tentativas.log", self.id));
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_MAX_BYTES) {
            let _ = std::fs::remove_file(&path);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "{now} {line}");
        }
    }

    /// Registra o resultado de uma tentativa, grava e escreve no log.
    pub fn record(&mut self, now: i64, outcome: Outcome, detail: &str) {
        let line = describe(&outcome, detail);
        let changed = self.last_logged.as_deref() != Some(line.as_str());
        let requested = !outcome.is_local();
        self.machine.finish(now, outcome);
        if requested || changed {
            self.log_attempt(now, &line);
            self.save();
            self.last_logged = Some(line);
        }
    }

    /// Retrato atual. Antes da primeira tentativa: `none` sem motivo, para o
    /// frontend não mostrar um erro que não aconteceu.
    pub fn snapshot(&self, now: i64) -> ProviderSnapshot {
        if self.machine.is_starting() {
            return ProviderSnapshot {
                provider: self.id,
                status: ProviderStatus::None,
                none_reason: None,
                ring: None,
                outer_ring: None,
                windows: Vec::new(),
                plan: None,
                fetched_at: None,
                retry_at: None,
                next_attempt_at: None,
                hidden: false,
            };
        }
        self.machine.snapshot(now)
    }
}

/// Todos os provedores, na ordem de `ORDER`, e o aviso que acorda o laço
/// quando o usuário liga uma IA (spec 023, FR-003).
pub struct Providers(pub Vec<Mutex<ProviderRuntime>>, Notify);

impl Providers {
    pub fn load<R: Runtime>(app: &AppHandle<R>) -> Self {
        let dir = app.path().app_data_dir().ok().map(|d| d.join("providers"));
        Self::in_dir(dir)
    }

    pub fn in_dir(dir: Option<PathBuf>) -> Self {
        Self(
            ORDER
                .iter()
                .map(|id| Mutex::new(ProviderRuntime::new(id, dir.clone())))
                .collect(),
            Notify::new(),
        )
    }

    /// Acorda o laço: uma IA religada é lida sem esperar a próxima volta. O
    /// intervalo mínimo de 5 minutos continua valendo.
    pub fn wake(&self) {
        self.1.notify_one();
    }

    /// Passa o tempo do "!" do tema a cada provedor (spec 011).
    pub fn set_hide_after(&self, ms: i64) {
        for rt in &self.0 {
            rt.lock().unwrap().machine.set_hide_after(ms);
        }
    }

    pub fn snapshots(&self, now: i64) -> Vec<ProviderSnapshot> {
        self.0
            .iter()
            .map(|rt| rt.lock().unwrap().snapshot(now))
            .collect()
    }
}

/// Linha do log, sem nenhum dado da conta: `"<tipo> <código>"`.
pub fn describe(outcome: &Outcome, detail: &str) -> String {
    let kind = match outcome {
        Outcome::Read(_) => "ok",
        Outcome::NothingMeasured => "sem-medicao",
        Outcome::NoLogin | Outcome::SignedOut => "sem-login",
        Outcome::NotInstalled => "nao-instalado",
        Outcome::AuthFailed => "login-expirado",
        Outcome::RateLimited(_) => "aguardar",
        Outcome::Failed => "falha",
    };
    format!("{kind} {detail}")
}

/// Uma volta do laço: cada provedor ligado que estiver na hora, um de cada
/// vez. Uma IA desligada em Provedores não é lida nem tem o CLI aberto (spec
/// 023); `enabled` é consultado de novo antes de cada uma.
/// `done` roda logo depois de cada provedor, para um Codex lento não atrasar
/// o aviso do Claude.
pub async fn run_round<E, F, Fut, D>(
    providers: &Providers,
    now: fn() -> i64,
    enabled: E,
    attempt: F,
    mut done: D,
) where
    E: Fn(&'static str) -> bool,
    F: Fn(&'static str) -> Fut,
    Fut: Future<Output = (Outcome, String)>,
    D: FnMut(),
{
    for runtime in &providers.0 {
        let (due, id) = {
            let rt = runtime.lock().unwrap();
            (rt.machine.should_attempt(now()), rt.id)
        };
        if due && enabled(id) {
            let (outcome, detail) = attempt(id).await;
            runtime.lock().unwrap().record(now(), outcome, &detail);
        }
        done();
    }
}

async fn attempt(id: &'static str, version: &str) -> (Outcome, String) {
    match id {
        codex::PROVIDER_ID => codex::attempt(version).await,
        grok::PROVIDER_ID => grok::attempt().await,
        copilot::PROVIDER_ID => copilot::attempt().await,
        gemini::PROVIDER_ID => gemini::attempt().await,
        _ => claude::attempt(version).await,
    }
}

/// Retrato sem o horário da próxima tentativa, para saber se algo mudou.
fn visible(s: &ProviderSnapshot) -> ProviderSnapshot {
    ProviderSnapshot {
        next_attempt_at: None,
        ..s.clone()
    }
}

fn emit<R: Runtime>(app: &AppHandle<R>, snapshot: &ProviderSnapshot) {
    let _ = app.emit_to(crate::notch_window::NOTCH_LABEL, CHANGED_EVENT, snapshot);
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        let _ = app.emit_to(SETTINGS_LABEL, CHANGED_EVENT, snapshot);
    }
}

/// A IA está ligada em Provedores (coluna "No notch")?
fn is_enabled<R: Runtime>(app: &AppHandle<R>, id: &str) -> bool {
    app.try_state::<Mutex<crate::notch_window::NotchRuntime>>()
        .is_none_or(|rt| rt.lock().unwrap().prefs.shown_providers().contains(&id))
}

/// Reenvia todos os retratos ao notch: a página suspensa pode ter perdido os
/// avisos.
pub fn resend<R: Runtime>(app: &AppHandle<R>) {
    for snapshot in current_snapshots(app) {
        let _ = app.emit_to(crate::notch_window::NOTCH_LABEL, CHANGED_EVENT, &snapshot);
    }
}

/// Laço: ao abrir e a cada 5 min no máximo por provedor (FR-007).
pub fn spawn_loop<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let version = app.package_info().version.to_string();
        let mut last_sent: HashMap<&'static str, ProviderSnapshot> = HashMap::new();
        loop {
            if let Some(providers) = app.try_state::<Providers>() {
                // Avisa quando muda, inclusive por envelhecimento (ok → stale),
                // logo depois de cada provedor.
                let announce = || {
                    let mut any = false;
                    for runtime in &providers.0 {
                        let rt = runtime.lock().unwrap();
                        if rt.machine.is_starting() {
                            continue;
                        }
                        let snap = rt.snapshot(now_ms());
                        if last_sent.get(rt.id).map(visible) != Some(visible(&snap)) {
                            emit(&app, &snap);
                            last_sent.insert(rt.id, snap);
                            any = true;
                        }
                    }
                    if any {
                        // Linhas primeiro: a pré-visualização das
                        // Configurações (spec 015) lê o layout já com a IA nova.
                        crate::notch_window::sync_rows(&app);
                        crate::settings_window::notify_changed(&app);
                    }
                };
                run_round(
                    &providers,
                    now_ms,
                    |id| is_enabled(&app, id),
                    |id| attempt(id, &version),
                    announce,
                )
                .await;
                // Espera a próxima volta ou uma IA religada.
                let _ = tokio::time::timeout(TICK, providers.1.notified()).await;
            } else {
                tokio::time::sleep(TICK).await;
            }
        }
    });
}

/// Sempre os dois provedores, na ordem Claude e Codex
/// (contracts/provider-snapshot.md da spec 005).
#[tauri::command]
pub fn get_provider_snapshots(providers: State<'_, Providers>) -> Vec<ProviderSnapshot> {
    providers.snapshots(now_ms())
}

/// Linhas da tela de Configurações (FR-016).
pub fn current_snapshots<R: Runtime>(app: &AppHandle<R>) -> Vec<ProviderSnapshot> {
    app.try_state::<Providers>()
        .map(|p| p.snapshots(now_ms()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{MIN_INTERVAL_MS, NoneReason, Reading, UsageWindow};
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

    static CLOCK: AtomicI64 = AtomicI64::new(1_767_000_000_000);
    fn clock() -> i64 {
        CLOCK.load(Ordering::SeqCst)
    }

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-providers-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn window_reset_is_a_visible_change_without_a_new_reading() {
        // O laço só avisa o frontend quando `visible` muda: a passagem do
        // reinício precisa contar como mudança (v0.3.1).
        let t0 = 1_767_000_000_000;
        let mut m = ProviderMachine::new("claude", provider::Saved::default());
        m.finish(
            t0,
            Outcome::Read(Reading {
                fetched_at: t0,
                plan: None,
                windows: vec![UsageWindow {
                    id: "five_hour".into(),
                    label: "Sessão atual (5 h)".into(),
                    percent: 37.0,
                    resets_at: Some(t0 + 60_000),
                    expired: false,
                }],
            }),
        );
        m.finish(t0 + 1, Outcome::AuthFailed);
        let before = m.snapshot(t0 + 30_000);
        let after = m.snapshot(t0 + 60_000);
        assert_ne!(visible(&before), visible(&after));
    }

    #[tokio::test]
    async fn loop_sees_the_ai_without_login_hide_within_one_tick() {
        // Spec 011, SC-003: o laço tenta de novo quem está sem login a cada
        // volta; quando passa o tempo do tema, o retrato muda (hidden) e o
        // `announce` avisa a tela e ajusta a janela.
        let t0 = 1_767_100_000_000;
        static NOW: AtomicI64 = AtomicI64::new(0);
        NOW.store(t0, Ordering::SeqCst);
        fn now() -> i64 {
            NOW.load(Ordering::SeqCst)
        }
        let providers = Providers::in_dir(None);
        providers.set_hide_after(3 * 60_000);
        let seen = Mutex::new(Vec::new());
        let mut last: Option<ProviderSnapshot> = None;
        let mut tick = 0;
        while tick <= 8 {
            run_round(
                &providers,
                now,
                |_| true,
                |_| async { (Outcome::NoLogin, "-".to_string()) },
                || {
                    let snap = providers.0[0].lock().unwrap().snapshot(now());
                    if last.as_ref().map(visible) != Some(visible(&snap)) {
                        seen.lock().unwrap().push((now() - t0, snap.hidden));
                        last = Some(snap);
                    }
                },
            )
            .await;
            tick += 1;
            NOW.store(t0 + tick * 30_000, Ordering::SeqCst);
        }
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen.first(), Some(&(0, false)));
        let hid = seen.iter().find(|(_, h)| *h).expect("some depois do tempo");
        assert!(hid.0 >= 180_000 && hid.0 <= 180_000 + TICK.as_millis() as i64);
    }

    #[test]
    fn log_line_never_carries_account_data() {
        let line = describe(&Outcome::RateLimited(Some(1000)), "http=429");
        assert_eq!(line, "aguardar http=429");
        assert_eq!(
            describe(&Outcome::NotInstalled, "motivo=-"),
            "nao-instalado motivo=-"
        );
    }

    #[test]
    fn snapshots_always_list_every_provider_in_order() {
        let providers = Providers::in_dir(None);
        let snaps = providers.snapshots(clock());
        let ids: Vec<&str> = snaps.iter().map(|s| s.provider).collect();
        assert_eq!(ids, ["claude", "codex", "grok", "copilot", "gemini"]);
        // Antes da primeira tentativa: `none` sem motivo, nunca erro.
        assert!(
            snaps
                .iter()
                .all(|s| s.status == ProviderStatus::None && s.none_reason.is_none())
        );
    }

    #[tokio::test]
    async fn one_provider_at_a_time_and_never_before_five_minutes() {
        let providers = Providers::in_dir(None);
        let in_flight = AtomicUsize::new(0);
        let max_in_flight = AtomicUsize::new(0);
        let calls = Mutex::new(Vec::new());
        let attempt = |id: &'static str| {
            let (in_flight, max_in_flight, calls) = (&in_flight, &max_in_flight, &calls);
            async move {
                let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                max_in_flight.fetch_max(now, Ordering::SeqCst);
                calls.lock().unwrap().push(id);
                tokio::task::yield_now().await;
                in_flight.fetch_sub(1, Ordering::SeqCst);
                (Outcome::Failed, "motivo=tempo".to_string())
            }
        };
        run_round(&providers, clock, |_| true, attempt, || ()).await;
        assert_eq!(
            *calls.lock().unwrap(),
            ["claude", "codex", "grok", "copilot", "gemini"]
        );
        // Volta seguinte antes de 5 min: ninguém tenta de novo (SC-005).
        CLOCK.fetch_add(MIN_INTERVAL_MS - 1, Ordering::SeqCst);
        run_round(&providers, clock, |_| true, attempt, || ()).await;
        assert_eq!(calls.lock().unwrap().len(), 5);
        CLOCK.fetch_add(1, Ordering::SeqCst);
        run_round(&providers, clock, |_| true, attempt, || ()).await;
        assert_eq!(calls.lock().unwrap().len(), 10);
        assert_eq!(max_in_flight.load(Ordering::SeqCst), 1);
    }

    /// Spec 023, FR-001 e FR-002: a IA desligada não é lida; religada, volta
    /// na volta seguinte; desligada no meio da volta, também não é lida.
    #[tokio::test]
    async fn an_ai_turned_off_is_never_read_until_it_is_turned_on() {
        fn now() -> i64 {
            1_767_200_000_000
        }
        let providers = Providers::in_dir(None);
        let on = Mutex::new(vec!["claude", "gemini"]);
        let calls = Mutex::new(Vec::new());
        let enabled = |id: &'static str| on.lock().unwrap().contains(&id);
        let attempt = |id: &'static str| {
            calls.lock().unwrap().push(id);
            async { (Outcome::Failed, "motivo=tempo".to_string()) }
        };
        run_round(&providers, now, enabled, attempt, || ()).await;
        assert_eq!(*calls.lock().unwrap(), ["claude", "gemini"]);
        // Nunca tentada: o retrato não inventa um erro.
        assert!(providers.0[1].lock().unwrap().machine.is_starting());

        on.lock().unwrap().push("codex");
        on.lock().unwrap().push("grok");
        let turn_off_grok = |id: &'static str| {
            calls.lock().unwrap().push(id);
            if id == "codex" {
                on.lock().unwrap().retain(|x| *x != "grok");
            }
            async { (Outcome::Failed, "motivo=tempo".to_string()) }
        };
        run_round(&providers, now, enabled, turn_off_grok, || ()).await;
        assert_eq!(*calls.lock().unwrap(), ["claude", "gemini", "codex"]);
    }

    #[tokio::test]
    async fn turning_an_ai_on_wakes_the_loop_even_if_it_was_busy() {
        let providers = Providers::in_dir(None);
        // Aviso dado no meio de uma volta: não se perde.
        providers.wake();
        tokio::time::timeout(Duration::from_secs(1), providers.1.notified())
            .await
            .expect("o laço acorda");
    }

    /// Um Codex lento não atrasa o aviso do Claude, e um Grok lento não
    /// atrasa o do Codex (spec 012, FR-007): cada resultado é anunciado antes
    /// de o próximo provedor começar.
    #[tokio::test]
    async fn claude_is_announced_before_a_slow_codex_starts() {
        let providers = Providers::in_dir(None);
        let events = Mutex::new(Vec::new());
        let attempt = |id: &'static str| {
            let events = &events;
            async move {
                events.lock().unwrap().push(format!("tenta {id}"));
                if id != "claude" {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                (Outcome::Failed, "motivo=tempo".to_string())
            }
        };
        let done = || {
            let ready: Vec<&str> = providers
                .0
                .iter()
                .filter_map(|rt| {
                    let rt = rt.lock().unwrap();
                    (!rt.machine.is_starting()).then_some(rt.id)
                })
                .collect();
            events
                .lock()
                .unwrap()
                .push(format!("avisa {}", ready.join("+")));
        };
        run_round(&providers, clock, |_| true, attempt, done).await;
        assert_eq!(
            *events.lock().unwrap(),
            [
                "tenta claude",
                "avisa claude",
                "tenta codex",
                "avisa claude+codex",
                "tenta grok",
                "avisa claude+codex+grok",
                "tenta copilot",
                "avisa claude+codex+grok+copilot",
                "tenta gemini",
                "avisa claude+codex+grok+copilot+gemini"
            ]
        );
    }

    #[test]
    fn not_installed_is_logged_once_and_keeps_old_claude_files() {
        let dir = temp("log");
        let mut rt = ProviderRuntime::new("codex", Some(dir.clone()));
        rt.record(1, Outcome::NotInstalled, "motivo=-");
        rt.record(2, Outcome::NotInstalled, "motivo=-");
        let log = std::fs::read_to_string(dir.join("codex-tentativas.log")).unwrap();
        assert_eq!(log, "1 nao-instalado motivo=-\n");
        assert_eq!(rt.snapshot(3).none_reason, Some(NoneReason::NotInstalled));
        // Mesmos nomes de arquivo da spec 003 para o Claude.
        let mut claude = ProviderRuntime::new("claude", Some(dir.clone()));
        claude.record(1, Outcome::Failed, "http=500");
        assert!(dir.join("claude.json").is_file());
        assert!(dir.join("claude-tentativas.log").is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// FR-010, FR-017 e SC-006: e-mail, conta e mensagem do Codex nunca vão
    /// para o arquivo de estado, o log ou o retrato enviado às janelas.
    #[tokio::test]
    async fn sentinel_account_data_never_leaves_memory() {
        use crate::codex::rpc::tests::fixture;
        let dir = temp("sentinela");
        let mut rt = ProviderRuntime::new("codex", Some(dir.clone()));
        let mut payloads = Vec::new();
        for (i, name) in [
            "campo-desconhecido.jsonl",
            "conta-sentinela.jsonl",
            "login-vencido.jsonl",
        ]
        .iter()
        .enumerate()
        {
            let (outcome, detail) =
                codex::attempt_with(&fixture(name), "1.0.0", Duration::from_secs(20)).await;
            let now = clock() + (i as i64) * MIN_INTERVAL_MS;
            rt.record(now, outcome, &detail);
            payloads.push(serde_json::to_string(&rt.snapshot(now)).unwrap());
        }
        let mut texts = payloads;
        texts.push(std::fs::read_to_string(dir.join("codex.json")).unwrap());
        texts.push(std::fs::read_to_string(dir.join("codex-tentativas.log")).unwrap());
        for text in &texts {
            for sentinel in ["SINTETICO", "example.invalid", "pessoa@", "disconnected"] {
                assert!(!text.contains(sentinel), "vazou {sentinel}: {text}");
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Spec 012, SC-002 e FR-006: as respostas sintéticas do Grok passam pela
    /// máquina até o estado do notch, e nada da conta nem mensagem do CLI vai
    /// para o arquivo de estado, o log ou o retrato.
    #[tokio::test]
    async fn grok_fixtures_reach_every_state_without_leaking_account_data() {
        use crate::grok::rpc::tests::{fake, fixture};
        use crate::provider::{DEFAULT_HIDE_AFTER_MS, STALE_AFTER_MS};
        let long = Duration::from_secs(20);
        let dir = temp("grok");
        let mut payloads = Vec::new();
        let mut rt = ProviderRuntime::new("grok", Some(dir.clone()));
        let t = now_ms();
        let (o, d) = grok::attempt_with(&fixture("billing-campo-desconhecido.jsonl"), long).await;
        let at = t;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.status, ProviderStatus::Ok);
        assert_eq!(s.ring.as_ref().unwrap().percent, 12.5);
        payloads.push(serde_json::to_string(&s).unwrap());
        // Uma falha depois de 15 min: o dado antigo fica, esmaecido.
        let later = t + STALE_AFTER_MS + 1;
        let (o, d) = grok::attempt_with(&fake("exit", None), long).await;
        rt.record(later, o, &d);
        assert_eq!(rt.snapshot(later).status, ProviderStatus::Stale);
        let (o, d) = grok::attempt_with(&fixture("erro-limite.jsonl"), long).await;
        let at = later + MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.status, ProviderStatus::Backoff);
        let (o, d) = grok::attempt_with(&fixture("login-vencido.jsonl"), long).await;
        let at = later + 100 * MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        payloads.push(serde_json::to_string(&s).unwrap());

        // Nunca entrou: "!" que some depois do tempo do tema (spec 011), e a
        // próxima consulta só depois de 5 minutos.
        let dir2 = temp("grok-sem-login");
        let mut off = ProviderRuntime::new("grok", Some(dir2.clone()));
        let (o, d) = grok::attempt_with(&fixture("nao-logado.jsonl"), long).await;
        let at = t;
        off.record(at, o, &d);
        let s = off.snapshot(at);
        assert_eq!(
            (s.status, s.none_reason, s.hidden),
            (ProviderStatus::None, Some(NoneReason::NotConnected), false)
        );
        assert!(off.snapshot(t + DEFAULT_HIDE_AFTER_MS + 1).hidden);
        assert!(!off.machine.should_attempt(t + MIN_INTERVAL_MS - 1));
        payloads.push(serde_json::to_string(&s).unwrap());

        let mut texts = payloads;
        for d in [&dir, &dir2] {
            texts.push(std::fs::read_to_string(d.join("grok.json")).unwrap());
            texts.push(std::fs::read_to_string(d.join("grok-tentativas.log")).unwrap());
        }
        for text in &texts {
            for sentinel in [
                "exemplo.invalid",
                "equipe",
                "grok login",
                "session expired",
                "Too Many",
            ] {
                assert!(!text.contains(sentinel), "vazou {sentinel}: {text}");
            }
        }
        for d in [dir, dir2] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Spec 018, SC-002 e FR-007: as respostas sintéticas do Copilot passam
    /// pela máquina até o estado do notch, e nada da conta nem mensagem do
    /// CLI vai para o arquivo de estado, o log ou o retrato.
    #[tokio::test]
    async fn copilot_fixtures_reach_every_state_without_leaking_account_data() {
        use crate::copilot::rpc::tests::{fake, fixture};
        use crate::provider::{DEFAULT_HIDE_AFTER_MS, STALE_AFTER_MS};
        let long = Duration::from_secs(20);
        let dir = temp("copilot");
        let mut payloads = Vec::new();
        let mut rt = ProviderRuntime::new("copilot", Some(dir.clone()));
        let t = now_ms();
        let (o, d) = copilot::attempt_with(&fixture("conta-sentinela.jsonl"), long).await;
        rt.record(t, o, &d);
        let s = rt.snapshot(t);
        assert_eq!(s.status, ProviderStatus::Ok);
        assert_eq!(s.ring.as_ref().unwrap().percent, 25.0);
        payloads.push(serde_json::to_string(&s).unwrap());
        // Free: chat no anel, sugestões no anel de fora (escolha do Rodrigo).
        let (o, d) = copilot::attempt_with(&fixture("quota-free.jsonl"), long).await;
        let at = t + MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.ring.as_ref().unwrap().label, "Chat");
        assert_eq!(s.outer_ring.as_ref().unwrap().label, "Sugestões de código");
        // Uma falha depois de 15 min: o dado antigo fica, esmaecido.
        let later = at + STALE_AFTER_MS + 1;
        let (o, d) = copilot::attempt_with(&fake("exit", None), long).await;
        rt.record(later, o, &d);
        assert_eq!(rt.snapshot(later).status, ProviderStatus::Stale);
        let (o, d) = copilot::attempt_with(&fixture("erro-limite.jsonl"), long).await;
        let at = later + MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        assert_eq!(rt.snapshot(at).status, ProviderStatus::Backoff);
        let (o, d) = copilot::attempt_with(&fixture("login-vencido.jsonl"), long).await;
        let at = later + 100 * MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        payloads.push(serde_json::to_string(&s).unwrap());
        let (o, d) = copilot::attempt_with(&fixture("metodo-inexistente.jsonl"), long).await;
        let at = at + 100 * MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        payloads.push(serde_json::to_string(&rt.snapshot(at)).unwrap());

        // Nunca entrou: "!" que some depois do tempo do tema (spec 011), e a
        // próxima consulta só depois de 5 minutos.
        let dir2 = temp("copilot-sem-login");
        let mut off = ProviderRuntime::new("copilot", Some(dir2.clone()));
        let (o, d) = copilot::attempt_with(&fixture("nao-logado.jsonl"), long).await;
        off.record(t, o, &d);
        let s = off.snapshot(t);
        assert_eq!(
            (s.status, s.none_reason, s.hidden),
            (ProviderStatus::None, Some(NoneReason::NotConnected), false)
        );
        assert!(off.snapshot(t + DEFAULT_HIDE_AFTER_MS + 1).hidden);
        assert!(!off.machine.should_attempt(t + MIN_INTERVAL_MS - 1));
        payloads.push(serde_json::to_string(&s).unwrap());
        // Ilimitado: sem medição, nunca 0%.
        let dir3 = temp("copilot-ilimitado");
        let mut unl = ProviderRuntime::new("copilot", Some(dir3.clone()));
        let (o, d) = copilot::attempt_with(&fixture("quota-ilimitado.jsonl"), long).await;
        unl.record(t, o, &d);
        let s = unl.snapshot(t);
        assert_eq!(
            (s.status, s.none_reason, s.ring.is_none()),
            (
                ProviderStatus::None,
                Some(NoneReason::NothingMeasured),
                true
            )
        );

        let log = std::fs::read_to_string(dir.join("copilot-tentativas.log")).unwrap();
        assert!(log.contains("codigo=-32601"), "{log}");
        let mut texts = payloads;
        for d in [&dir, &dir2] {
            texts.push(std::fs::read_to_string(d.join("copilot.json")).unwrap());
            texts.push(std::fs::read_to_string(d.join("copilot-tentativas.log")).unwrap());
        }
        for text in &texts {
            for sentinel in [
                "SINTETICO",
                "example.invalid",
                "pessoa@",
                "Bad credentials",
                "Not authenticated",
                "rate limit",
            ] {
                assert!(!text.contains(sentinel), "vazou {sentinel}: {text}");
            }
        }
        for d in [dir, dir2, dir3] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Spec 019, SC-002 e FR-006: as respostas sintéticas do Gemini passam
    /// pela máquina até o estado do notch, e nada da conta nem mensagem do
    /// CLI vai para o arquivo de estado, o log ou o retrato.
    #[tokio::test]
    async fn gemini_fixtures_reach_every_state_without_leaking_account_data() {
        use crate::gemini::run::tests::{fake, fixture};
        use crate::provider::{DEFAULT_HIDE_AFTER_MS, STALE_AFTER_MS};
        let long = Duration::from_secs(20);
        let dir = temp("gemini");
        let mut payloads = Vec::new();
        let mut rt = ProviderRuntime::new("gemini", Some(dir.clone()));
        let t = now_ms();
        let (o, d) = gemini::attempt_with(&fixture("usage-conta-sentinela.json"), long).await;
        rt.record(t, o, &d);
        let s = rt.snapshot(t);
        assert_eq!(s.status, ProviderStatus::Ok);
        assert_eq!(s.ring.as_ref().unwrap().percent, 25.0);
        assert_eq!(s.ring.as_ref().unwrap().label, "Semana");
        assert!(s.outer_ring.is_none(), "Free: sem anel de fora");
        payloads.push(serde_json::to_string(&s).unwrap());
        // Planos pagos: 5 horas no anel e a semana fora, como o Claude.
        let (o, d) = gemini::attempt_with(&fixture("usage-pro.json"), long).await;
        let at = t + MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.ring.as_ref().unwrap().label, "5 h");
        assert_eq!(s.outer_ring.as_ref().unwrap().label, "Semana");
        // Uma falha depois de 15 min: o dado antigo fica, esmaecido.
        let later = at + STALE_AFTER_MS + 1;
        let (o, d) = gemini::attempt_with(&fixture("erro-generico.txt"), long).await;
        rt.record(later, o, &d);
        assert_eq!(rt.snapshot(later).status, ProviderStatus::Stale);
        let (o, d) = gemini::attempt_with(&fixture("erro-limite.txt"), long).await;
        let at = later + MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        assert_eq!(rt.snapshot(at).status, ProviderStatus::Backoff);
        let (o, d) = gemini::attempt_with(&fixture("erro-login-vencido.txt"), long).await;
        let at = later + 100 * MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        let s = rt.snapshot(at);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        payloads.push(serde_json::to_string(&s).unwrap());
        let (o, d) = gemini::attempt_with(&fake("silent"), Duration::from_secs(2)).await;
        let at = at + 100 * MIN_INTERVAL_MS;
        rt.record(at, o, &d);
        payloads.push(serde_json::to_string(&rt.snapshot(at)).unwrap());
        // Erro sem leitura anterior: `error`, sem anel.
        let dir4 = temp("gemini-erro");
        let mut err = ProviderRuntime::new("gemini", Some(dir4.clone()));
        let (o, d) = gemini::attempt_with(&fixture("erro-cli-antigo.txt"), long).await;
        err.record(t, o, &d);
        let s = err.snapshot(t);
        assert_eq!((s.status, s.ring.is_none()), (ProviderStatus::Error, true));
        std::fs::remove_dir_all(dir4).unwrap();

        // Nunca entrou: "!" que some depois do tempo do tema (spec 011).
        let dir2 = temp("gemini-sem-login");
        let mut off = ProviderRuntime::new("gemini", Some(dir2.clone()));
        let (o, d) = gemini::attempt_with(&fixture("erro-nao-logado.txt"), long).await;
        off.record(t, o, &d);
        let s = off.snapshot(t);
        assert_eq!(
            (s.status, s.none_reason, s.hidden),
            (ProviderStatus::None, Some(NoneReason::NotConnected), false)
        );
        assert!(off.snapshot(t + DEFAULT_HIDE_AFTER_MS + 1).hidden);
        payloads.push(serde_json::to_string(&s).unwrap());
        // Só modelos de terceiros: sem medição, nunca 0%.
        let dir3 = temp("gemini-terceiros");
        let mut third = ProviderRuntime::new("gemini", Some(dir3.clone()));
        let (o, d) = gemini::attempt_with(&fixture("usage-so-terceiros.json"), long).await;
        third.record(t, o, &d);
        let s = third.snapshot(t);
        assert_eq!(
            (s.status, s.none_reason, s.ring.is_none()),
            (
                ProviderStatus::None,
                Some(NoneReason::NothingMeasured),
                true
            )
        );

        let log = std::fs::read_to_string(dir.join("gemini-tentativas.log")).unwrap();
        assert!(log.contains("motivo=tempo"), "{log}");
        let mut texts = payloads;
        for d in [&dir, &dir2] {
            texts.push(std::fs::read_to_string(d.join("gemini.json")).unwrap());
            texts.push(std::fs::read_to_string(d.join("gemini-tentativas.log")).unwrap());
        }
        for text in &texts {
            for sentinel in [
                "sentinela",
                "SENTINELA",
                "example.invalid",
                "Please sign in",
                "Unauthorized",
                "RESOURCE_EXHAUSTED",
                "network unreachable",
            ] {
                assert!(!text.contains(sentinel), "vazou {sentinel}: {text}");
            }
        }
        for d in [dir, dir2, dir3] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }
}
