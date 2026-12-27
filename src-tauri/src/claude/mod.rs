//! Provedor Claude (spec 003): laço de leitura e ligação com o Tauri.
//!
//! A lógica fica nos módulos puros: `credentials` (login, só leitura),
//! `response` (formato da resposta), `client` (HTTP) e `crate::provider`
//! (estados). Aqui só se agenda, grava o estado e avisa as janelas.

pub mod client;
pub mod credentials;
pub mod response;

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::provider::{self, Outcome, ProviderMachine, ProviderSnapshot};
use crate::settings_window::SETTINGS_LABEL;
use credentials::LoginError;

pub const PROVIDER_ID: &str = "claude";
pub const CHANGED_EVENT: &str = "provider://changed";
/// O laço acorda a cada 30 s para perceber a volta da suspensão (research.md R4).
const TICK: Duration = Duration::from_secs(30);
const LOG_MAX_BYTES: u64 = 64 * 1024;

pub struct ClaudeRuntime {
    pub machine: ProviderMachine,
    dir: Option<PathBuf>,
    /// Último resultado registrado: sem login, o arquivo é relido a cada
    /// 30 s, mas só grava e registra quando o resultado muda.
    last_logged: Option<String>,
}

impl ClaudeRuntime {
    fn state_path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join("claude.json"))
    }

    fn save(&self) {
        if let Some(path) = self.state_path()
            && let Err(error) = provider::store_saved(&path, &self.machine.saved())
        {
            eprintln!("AI Notch: não foi possível guardar o estado do Claude ({error})");
        }
    }

    /// Log local de tentativas: só horário e resultado (SC-005). Nunca token,
    /// corpo de resposta ou dado da conta.
    fn log_attempt(&self, now: i64, result: &str) {
        let Some(dir) = &self.dir else { return };
        let path = dir.join("claude-tentativas.log");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_MAX_BYTES) {
            let _ = std::fs::remove_file(&path);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "{now} {result}");
        }
    }
}

pub fn load_runtime<R: Runtime>(app: &AppHandle<R>) -> ClaudeRuntime {
    let dir = app.path().app_data_dir().ok().map(|d| d.join("providers"));
    let saved = dir
        .as_ref()
        .map(|d| provider::load_saved(&d.join("claude.json")))
        .unwrap_or_default();
    ClaudeRuntime {
        machine: ProviderMachine::new(PROVIDER_ID, saved),
        dir,
        last_logged: None,
    }
}

/// Resumo do resultado para o log, sem nenhum dado da conta.
fn describe(outcome: &Outcome, status: Option<u16>) -> String {
    let code = status.map_or("-".to_string(), |s| s.to_string());
    let kind = match outcome {
        Outcome::Read(_) => "ok",
        Outcome::NothingMeasured => "sem-medicao",
        Outcome::NoLogin => "sem-login",
        Outcome::AuthFailed => "login-expirado",
        Outcome::RateLimited(_) => "aguardar",
        Outcome::Failed => "falha",
    };
    format!("{kind} http={code}")
}

/// Resultado de um login que não pode ser usado. Nenhum desses casos vai
/// para a rede: só um login válido chega ao `client::fetch` (FR-003).
pub fn outcome_for_login_error(error: &LoginError) -> Outcome {
    match error {
        // Sem login: Claude não conectado.
        LoginError::Missing => Outcome::NoLogin,
        // Vencido ou de outro emissor: nunca é enviado.
        LoginError::Expired | LoginError::WrongIssuer => Outcome::AuthFailed,
        // Arquivo pela metade: tenta de novo depois, sem virar `needsAuth`.
        LoginError::Unreadable => Outcome::Failed,
    }
}

/// Uma tentativa: lê o login e, se ele for válido, consulta o consumo.
async fn attempt(version: &str) -> (Outcome, Option<u16>) {
    let now = client::now_ms();
    let Some(path) = credentials::default_path() else {
        return (Outcome::NoLogin, None);
    };
    match credentials::read(&path, now) {
        Ok(login) => client::fetch(&login, version).await,
        Err(error) => (outcome_for_login_error(&error), None),
    }
}

/// Retrato atual; `None` antes da primeira tentativa (o notch mostra o nome
/// do app em vez de um erro que não aconteceu).
fn snapshot_of<R: Runtime>(app: &AppHandle<R>) -> Option<ProviderSnapshot> {
    let rt = app.try_state::<Mutex<ClaudeRuntime>>()?;
    let rt = rt.lock().unwrap();
    if rt.machine.is_starting() {
        return None;
    }
    Some(rt.machine.snapshot(client::now_ms()))
}

fn emit<R: Runtime>(app: &AppHandle<R>, snapshot: &ProviderSnapshot) {
    let _ = app.emit_to(crate::notch_window::NOTCH_LABEL, CHANGED_EVENT, snapshot);
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        let _ = app.emit_to(SETTINGS_LABEL, CHANGED_EVENT, snapshot);
        crate::settings_window::notify_changed(app);
    }
}

/// Retrato sem o horário da próxima tentativa, para saber se algo mudou.
fn visible(s: &ProviderSnapshot) -> ProviderSnapshot {
    ProviderSnapshot {
        next_attempt_at: None,
        ..s.clone()
    }
}

/// Laço: ao abrir e a cada 5 min no máximo, respeitando `Retry-After` (FR-005, FR-006).
pub fn spawn_loop<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let version = app.package_info().version.to_string();
        let mut last_sent: Option<ProviderSnapshot> = None;
        loop {
            let due = app
                .try_state::<Mutex<ClaudeRuntime>>()
                .is_some_and(|rt| rt.lock().unwrap().machine.should_attempt(client::now_ms()));
            if due {
                let (outcome, status) = attempt(&version).await;
                if let Some(rt) = app.try_state::<Mutex<ClaudeRuntime>>() {
                    let mut rt = rt.lock().unwrap();
                    let now = client::now_ms();
                    let line = describe(&outcome, status);
                    // Sem login não houve requisição: só registra se mudou.
                    let changed = rt.last_logged.as_deref() != Some(line.as_str());
                    let requested = outcome != Outcome::NoLogin;
                    rt.machine.finish(now, outcome);
                    if requested || changed {
                        rt.log_attempt(now, &line);
                        rt.save();
                        rt.last_logged = Some(line);
                    }
                }
            }
            // Avisa quando muda, inclusive por envelhecimento (ok → stale).
            if let Some(snap) = snapshot_of(&app)
                && last_sent.as_ref().map(visible) != Some(visible(&snap))
            {
                emit(&app, &snap);
                last_sent = Some(snap);
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

/// `null` antes da primeira tentativa (contracts/provider-snapshot.md).
#[tauri::command]
pub fn get_provider_snapshot(runtime: State<'_, Mutex<ClaudeRuntime>>) -> Option<ProviderSnapshot> {
    let rt = runtime.lock().unwrap();
    (!rt.machine.is_starting()).then(|| rt.machine.snapshot(client::now_ms()))
}

/// Linha da tela de Configurações (FR-017).
pub fn current_snapshot<R: Runtime>(app: &AppHandle<R>) -> Option<ProviderSnapshot> {
    snapshot_of(app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{Reading, Saved, UsageWindow};

    #[test]
    fn window_reset_is_a_visible_change_without_a_new_reading() {
        // O laço só avisa o frontend quando `visible` muda: a passagem do
        // reinício precisa contar como mudança (v0.3.1).
        let t0 = 1_767_000_000_000;
        let mut m = ProviderMachine::new(PROVIDER_ID, Saved::default());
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

    #[test]
    fn unusable_login_never_reaches_the_network() {
        assert_eq!(
            outcome_for_login_error(&LoginError::Missing),
            Outcome::NoLogin
        );
        assert_eq!(
            outcome_for_login_error(&LoginError::Expired),
            Outcome::AuthFailed
        );
        assert_eq!(
            outcome_for_login_error(&LoginError::WrongIssuer),
            Outcome::AuthFailed
        );
        assert_eq!(
            outcome_for_login_error(&LoginError::Unreadable),
            Outcome::Failed
        );
    }

    #[test]
    fn log_line_never_carries_account_data() {
        let line = describe(&Outcome::RateLimited(Some(1000)), Some(429));
        assert_eq!(line, "aguardar http=429");
        assert_eq!(describe(&Outcome::NoLogin, None), "sem-login http=-");
    }
}
