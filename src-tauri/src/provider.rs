//! Estado de um provedor de consumo (spec 003).
//!
//! Modelo: `specs/003-provedor-claude/data-model.md`. A máquina é pura, com o
//! relógio injetado (milissegundos desde 1970), e testada sem rede. O retrato
//! (`ProviderSnapshot`) é o único dado que vai ao frontend: nunca carrega
//! token, e-mail ou identificador de conta.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const MINUTE_MS: i64 = 60_000;
/// Intervalo mínimo entre tentativas (constituição, princípio III).
pub const MIN_INTERVAL_MS: i64 = 5 * MINUTE_MS;
/// Depois disso, uma leitura bem-sucedida passa a ser mostrada como antiga.
pub const STALE_AFTER_MS: i64 = 15 * MINUTE_MS;
/// Espera depois de um 429 sem `Retry-After` válido.
pub const DEFAULT_BACKOFF_MS: i64 = 15 * MINUTE_MS;
/// Maior espera aceita: protege contra `Retry-After` absurdo e relógio errado.
pub const MAX_BACKOFF_MS: i64 = 24 * 60 * MINUTE_MS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderStatus {
    Ok,
    Stale,
    NeedsAuth,
    Backoff,
    Error,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NoneReason {
    NotConnected,
    NothingMeasured,
    /// Codex CLI não encontrado (spec 005).
    NotInstalled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub id: String,
    pub label: String,
    pub percent: f64,
    pub resets_at: Option<i64>,
    /// A janela já reiniciou depois da leitura: o percentual não vale mais e
    /// aparece como "—". Calculado no retrato; nunca vem do servidor.
    #[serde(default, skip_deserializing)]
    pub expired: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub fetched_at: i64,
    pub plan: Option<String>,
    pub windows: Vec<UsageWindow>,
}

impl Reading {
    /// Janela do anel: 5 horas do Claude (ou `primary` do Codex); sem ela,
    /// a semanal do Claude (ou `secondary` do Codex); sem nenhuma, a primeira.
    pub fn ring_window(&self) -> Option<&UsageWindow> {
        let by_id = |ids: [&str; 2]| self.windows.iter().find(|w| ids.contains(&w.id.as_str()));
        by_id(["five_hour", "primary"])
            .or_else(|| by_id(["seven_day", "secondary"]))
            .or_else(|| self.windows.first())
    }

    /// Anel de fora, mais fino (spec 013): a semana, quando o anel principal
    /// é a sessão de 5 h (Claude, ou Codex pago). Grok e Codex Free: nenhum.
    pub fn outer_window(&self) -> Option<&UsageWindow> {
        let main = self.ring_window()?;
        // Copilot Free (spec 018): chat no anel, sugestões de código fora.
        if main.id == "chat" {
            return self.windows.iter().find(|w| w.id == "completions");
        }
        if !["five_hour", "primary"].contains(&main.id.as_str()) {
            return None;
        }
        self.windows
            .iter()
            .find(|w| ["seven_day", "secondary"].contains(&w.id.as_str()))
    }
}

impl Outcome {
    /// Resultado decidido sem consultar o provedor (sem login, sem o programa).
    pub fn is_local(&self) -> bool {
        matches!(self, Outcome::NoLogin | Outcome::NotInstalled)
    }
}

/// Resultado de uma tentativa de leitura (data-model.md, `Outcome`).
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Read(Reading),
    NothingMeasured,
    NoLogin,
    /// O CLI foi consultado e respondeu que não há login (spec 012): igual a
    /// `NoLogin` no notch ("!" que some), mas conta para os 5 minutos.
    SignedOut,
    /// Codex CLI não encontrado: não houve consulta (spec 005).
    NotInstalled,
    AuthFailed,
    /// `retry_after`: o que o servidor pediu, em ms (ausente ou inválido: `None`).
    RateLimited(Option<i64>),
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ring {
    pub label: String,
    pub percent: f64,
    /// Ver `UsageWindow::expired`.
    pub expired: bool,
}

/// Retrato para o frontend (contracts/provider-snapshot.md).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSnapshot {
    pub provider: &'static str,
    pub status: ProviderStatus,
    pub none_reason: Option<NoneReason>,
    pub ring: Option<Ring>,
    /// Anel de fora, mais fino: a semana (spec 013).
    pub outer_ring: Option<Ring>,
    pub windows: Vec<UsageWindow>,
    pub plan: Option<String>,
    pub fetched_at: Option<i64>,
    pub retry_at: Option<i64>,
    pub next_attempt_at: Option<i64>,
    /// IA sem login há mais que o tempo do tema: fora do notch (spec 011,
    /// FR-009). O Rust decide, para a janela e o desenho contarem igual.
    pub hidden: bool,
}

/// Quantas IAs o notch mostra (spec 006, research.md R4), com a mesma regra
/// do frontend (`notchProviders`, spec 005): o Claude depois da primeira
/// tentativa; o Codex só quando tem algo a mostrar. No mínimo 1, para o
/// aviso "AI Notch"; no máximo todas as IAs do app (spec 019, sem "+N").
/// Só contam as IAs ligadas na lista do notch (spec 016).
pub fn notch_rows(snapshots: &[ProviderSnapshot], chosen: &[&str]) -> u8 {
    let shown = snapshots
        .iter()
        .filter(|s| !s.hidden)
        .filter(|s| chosen.contains(&s.provider))
        .filter(|s| match s.provider {
            // Sem login, o Codex também aparece como "!" até sumir (spec 011).
            // O Grok (spec 012), o Copilot (spec 018) e o Gemini (spec 019)
            // seguem a mesma regra.
            "codex" | "grok" | "copilot" | "gemini" => {
                matches!(
                    s.status,
                    ProviderStatus::Ok
                        | ProviderStatus::Stale
                        | ProviderStatus::Backoff
                        | ProviderStatus::NeedsAuth
                ) || s.none_reason == Some(NoneReason::NotConnected)
            }
            _ => !(s.status == ProviderStatus::None && s.none_reason.is_none()),
        })
        .count();
    shown.clamp(1, usize::from(crate::placement::MAX_ROWS)) as u8
}

/// Estado que muda com as tentativas (sem o "envelhecimento", calculado no
/// retrato). É guardado em disco para reabrir no mesmo estado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Base {
    #[default]
    /// Ainda não houve tentativa nesta execução nem leitura guardada.
    Starting,
    Ok,
    Failed,
    NeedsAuth,
    Backoff,
    NotConnected,
    NothingMeasured,
    NotInstalled,
}

/// Máquina pura do provedor (data-model.md, `ProviderMachine`).
#[derive(Debug, Clone)]
pub struct ProviderMachine {
    provider: &'static str,
    base: Base,
    reading: Option<Reading>,
    last_attempt: Option<i64>,
    retry_at: Option<i64>,
    /// Primeira tentativa sem login desde a última mudança de estado. Só na
    /// memória: ao reabrir, o "!" volta pelo tempo inteiro (spec 011).
    disconnected_since: Option<i64>,
    /// Tempo do "!" antes de sumir, do tema (`usage.disconnectedHideSeconds`).
    hide_after_ms: i64,
}

/// Padrão do tempo do "!" (spec 011, FR-009): 3 minutos.
pub const DEFAULT_HIDE_AFTER_MS: i64 = 3 * MINUTE_MS;

impl ProviderMachine {
    pub fn new(provider: &'static str, saved: Saved) -> Self {
        let base = match saved.base {
            Base::Starting if saved.retry_at.is_some() => Base::Backoff,
            Base::Starting if saved.reading.is_some() => Base::Ok,
            base => base,
        };
        Self {
            provider,
            base,
            reading: saved.reading,
            last_attempt: saved.last_attempt,
            retry_at: saved.retry_at,
            disconnected_since: None,
            hide_after_ms: DEFAULT_HIDE_AFTER_MS,
        }
    }

    /// Tempo do tema para a IA sem login sumir do notch (spec 011).
    pub fn set_hide_after(&mut self, ms: i64) {
        self.hide_after_ms = ms.max(0);
    }

    /// Momento da próxima tentativa permitida. Horários no futuro distante
    /// (relógio corrigido para trás) não travam as leituras: uma última
    /// tentativa no futuro libera a próxima já, e a espera no máximo como 24 h.
    pub fn next_attempt_at(&self, now: i64) -> i64 {
        let after_interval = self.last_attempt.map_or(0, |t| {
            // Tentativa "no futuro": o relógio voltou; pode tentar já.
            if t > now { now } else { t + MIN_INTERVAL_MS }
        });
        let retry = self
            .retry_at
            .filter(|&t| t <= now + MAX_BACKOFF_MS)
            .unwrap_or(0);
        after_interval.max(retry)
    }

    /// Ainda não houve nenhuma tentativa nem estado guardado.
    pub fn is_starting(&self) -> bool {
        self.base == Base::Starting
    }

    /// Pode tentar agora? Nunca antes de 5 min da última tentativa nem antes
    /// do fim do `Retry-After` (FR-005, FR-006).
    pub fn should_attempt(&self, now: i64) -> bool {
        now >= self.next_attempt_at(now)
    }

    /// Registra o resultado de uma tentativa (tabela de transições do data-model.md).
    pub fn finish(&mut self, now: i64, outcome: Outcome) {
        // Sem login ou sem o programa não houve consulta: não conta para o
        // intervalo mínimo.
        if !outcome.is_local() {
            self.last_attempt = Some(now);
        }
        // Conta o tempo do "!" a partir da primeira tentativa sem login.
        if matches!(outcome, Outcome::NoLogin | Outcome::SignedOut) {
            self.disconnected_since.get_or_insert(now);
        } else {
            self.disconnected_since = None;
        }
        match outcome {
            Outcome::Read(reading) => {
                self.base = Base::Ok;
                self.reading = Some(reading);
                self.retry_at = None;
            }
            Outcome::NothingMeasured => {
                self.base = Base::NothingMeasured;
                self.reading = None;
                self.retry_at = None;
            }
            Outcome::NoLogin | Outcome::SignedOut => {
                self.base = Base::NotConnected;
                self.reading = None;
                self.retry_at = None;
            }
            Outcome::NotInstalled => {
                // Guarda a leitura: um PATH passageiro não apaga o histórico
                // (spec 005, data-model.md).
                // Mantém também a espera de um 429 anterior.
                self.base = Base::NotInstalled;
            }
            Outcome::AuthFailed => {
                self.base = Base::NeedsAuth;
                self.retry_at = None;
            }
            Outcome::RateLimited(retry_after) => {
                let wait = retry_after
                    .unwrap_or(DEFAULT_BACKOFF_MS)
                    .clamp(MIN_INTERVAL_MS, MAX_BACKOFF_MS);
                self.base = Base::Backoff;
                self.retry_at = Some(now + wait);
            }
            Outcome::Failed => {
                self.base = Base::Failed;
                self.retry_at = None;
            }
        }
    }

    pub fn snapshot(&self, now: i64) -> ProviderSnapshot {
        let (status, none_reason) = match self.base {
            Base::Starting => (ProviderStatus::Error, None),
            Base::Ok => match &self.reading {
                Some(r) if now - r.fetched_at <= STALE_AFTER_MS => (ProviderStatus::Ok, None),
                Some(_) => (ProviderStatus::Stale, None),
                None => (ProviderStatus::Error, None),
            },
            Base::Failed => {
                if self.reading.is_some() {
                    (ProviderStatus::Stale, None)
                } else {
                    (ProviderStatus::Error, None)
                }
            }
            Base::NeedsAuth => (ProviderStatus::NeedsAuth, None),
            Base::Backoff => {
                if self
                    .retry_at
                    .is_some_and(|t| now < t && t <= now + MAX_BACKOFF_MS)
                {
                    (ProviderStatus::Backoff, None)
                } else if self.reading.is_some() {
                    (ProviderStatus::Stale, None)
                } else {
                    (ProviderStatus::Error, None)
                }
            }
            Base::NotConnected => (ProviderStatus::None, Some(NoneReason::NotConnected)),
            Base::NothingMeasured => (ProviderStatus::None, Some(NoneReason::NothingMeasured)),
            Base::NotInstalled => (ProviderStatus::None, Some(NoneReason::NotInstalled)),
        };
        // Leitura só onde ela ainda diz algo. Com o login vencido, a última
        // leitura continua visível, esmaecida (v0.3.1, research.md R12); em
        // `error` e `none`, o card mostra só a mensagem (FR-009).
        let reading = match status {
            ProviderStatus::Ok
            | ProviderStatus::Stale
            | ProviderStatus::Backoff
            | ProviderStatus::NeedsAuth => self.reading.as_ref(),
            _ => None,
        };
        let expired = |w: &UsageWindow| w.resets_at.is_some_and(|t| t <= now);
        let to_ring = |w: &UsageWindow| Ring {
            label: w.label.clone(),
            percent: w.percent,
            expired: expired(w),
        };
        let ring = reading.and_then(|r| r.ring_window()).map(to_ring);
        let outer_ring = reading.and_then(|r| r.outer_window()).map(to_ring);
        let windows = reading
            .map(|r| {
                r.windows
                    .iter()
                    .map(|w| UsageWindow {
                        expired: expired(w),
                        ..w.clone()
                    })
                    .collect()
            })
            .unwrap_or_default();
        ProviderSnapshot {
            provider: self.provider,
            status,
            none_reason,
            ring,
            outer_ring,
            windows,
            plan: reading.and_then(|r| r.plan.clone()),
            fetched_at: reading.map(|r| r.fetched_at),
            retry_at: if status == ProviderStatus::Backoff {
                self.retry_at
            } else {
                None
            },
            next_attempt_at: Some(self.next_attempt_at(now)),
            hidden: self.base == Base::NotConnected
                && self
                    .disconnected_since
                    .is_some_and(|t| now - t >= self.hide_after_ms),
        }
    }

    pub fn saved(&self) -> Saved {
        Saved {
            version: 1,
            base: self.base,
            last_attempt: self.last_attempt,
            retry_at: self.retry_at,
            reading: self.reading.clone(),
        }
    }
}

/// Conteúdo de `providers/<provedor>.json`: sem token, sem e-mail.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub base: Base,
    #[serde(default)]
    pub last_attempt: Option<i64>,
    #[serde(default)]
    pub retry_at: Option<i64>,
    #[serde(default)]
    pub reading: Option<Reading>,
}

/// Lê o estado guardado; arquivo ausente ou ilegível vale como vazio.
pub fn load_saved(path: &Path) -> Saved {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Grava de forma atômica (arquivo temporário + renomear).
pub fn store_saved(path: &Path, saved: &Saved) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(saved)?)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_767_000_000_000;

    fn reading(at: i64) -> Reading {
        Reading {
            fetched_at: at,
            plan: Some("Plano Max".into()),
            windows: vec![
                UsageWindow {
                    id: "five_hour".into(),
                    label: "Sessão atual (5 h)".into(),
                    percent: 37.0,
                    resets_at: Some(at + 60 * MINUTE_MS),
                    expired: false,
                },
                UsageWindow {
                    id: "seven_day".into(),
                    label: "Semana".into(),
                    percent: 12.0,
                    resets_at: None,
                    expired: false,
                },
            ],
        }
    }

    fn fresh() -> ProviderMachine {
        ProviderMachine::new("claude", Saved::default())
    }

    #[test]
    fn first_attempt_is_allowed_at_once() {
        assert!(fresh().should_attempt(T0));
    }

    #[test]
    fn never_attempts_before_five_minutes() {
        let mut m = fresh();
        m.finish(T0, Outcome::Failed);
        assert!(!m.should_attempt(T0 + MIN_INTERVAL_MS - 1));
        assert!(m.should_attempt(T0 + MIN_INTERVAL_MS));
    }

    #[test]
    fn read_is_ok_then_stale_after_fifteen_minutes() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        let s = m.snapshot(T0 + MINUTE_MS);
        assert_eq!(s.status, ProviderStatus::Ok);
        assert_eq!(
            s.ring,
            Some(Ring {
                label: "Sessão atual (5 h)".into(),
                percent: 37.0,
                expired: false
            })
        );
        assert_eq!(s.plan.as_deref(), Some("Plano Max"));
        assert_eq!(
            m.snapshot(T0 + STALE_AFTER_MS + 1).status,
            ProviderStatus::Stale
        );
    }

    #[test]
    fn failure_with_reading_is_stale_and_without_is_error() {
        let mut m = fresh();
        m.finish(T0, Outcome::Failed);
        let s = m.snapshot(T0);
        assert_eq!(s.status, ProviderStatus::Error);
        assert_eq!(s.ring, None, "dado ausente nunca vira 0%");
        m.finish(
            T0 + MIN_INTERVAL_MS,
            Outcome::Read(reading(T0 + MIN_INTERVAL_MS)),
        );
        m.finish(T0 + 2 * MIN_INTERVAL_MS, Outcome::Failed);
        let s = m.snapshot(T0 + 2 * MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::Stale);
        assert!(s.ring.is_some());
    }

    #[test]
    fn auth_failure_keeps_the_last_reading_until_each_window_resets() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::AuthFailed);
        let s = m.snapshot(T0 + MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        // Último percentual, com a idade do dado (v0.3.1).
        let ring = s.ring.expect("anel com a última leitura");
        assert_eq!((ring.percent, ring.expired), (37.0, false));
        assert_eq!(s.fetched_at, Some(T0));
        assert_eq!(s.windows.len(), 2);
        assert!(s.windows.iter().all(|w| !w.expired));

        // Passou o reinício da janela de 5 h: o número antigo não vale mais.
        let later = m.snapshot(T0 + 60 * MINUTE_MS);
        assert!(later.ring.unwrap().expired);
        assert!(later.windows[0].expired);
        // Sem horário de reinício, a janela continua valendo.
        assert!(!later.windows[1].expired);
    }

    #[test]
    fn auth_failure_without_reading_has_no_ring() {
        let mut m = fresh();
        m.finish(T0, Outcome::AuthFailed);
        let s = m.snapshot(T0);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        assert_eq!(s.ring, None, "dado ausente nunca vira 0%");
        assert!(s.windows.is_empty());
    }

    #[test]
    fn expired_window_is_marked_also_with_a_stale_reading() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        let s = m.snapshot(T0 + 61 * MINUTE_MS);
        assert_eq!(s.status, ProviderStatus::Stale);
        assert!(s.ring.unwrap().expired);
    }

    #[test]
    fn rate_limit_respects_retry_after_with_five_minute_floor() {
        let mut m = fresh();
        m.finish(T0, Outcome::RateLimited(Some(20 * MINUTE_MS)));
        let s = m.snapshot(T0);
        assert_eq!(s.status, ProviderStatus::Backoff);
        assert_eq!(s.retry_at, Some(T0 + 20 * MINUTE_MS));
        assert!(!m.should_attempt(T0 + 19 * MINUTE_MS));
        assert!(m.should_attempt(T0 + 20 * MINUTE_MS));

        let mut short = fresh();
        short.finish(T0, Outcome::RateLimited(Some(10_000)));
        assert_eq!(short.snapshot(T0).retry_at, Some(T0 + MIN_INTERVAL_MS));

        let mut none = fresh();
        none.finish(T0, Outcome::RateLimited(None));
        assert_eq!(none.snapshot(T0).retry_at, Some(T0 + DEFAULT_BACKOFF_MS));
    }

    #[test]
    fn backoff_keeps_the_old_ring_dimmed_and_ends_on_time() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(
            T0 + MIN_INTERVAL_MS,
            Outcome::RateLimited(Some(10 * MINUTE_MS)),
        );
        let s = m.snapshot(T0 + MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::Backoff);
        assert!(s.ring.is_some());
        let after = m.snapshot(T0 + MIN_INTERVAL_MS + 10 * MINUTE_MS);
        assert_eq!(after.status, ProviderStatus::Stale);
        assert_eq!(after.retry_at, None);
    }

    #[test]
    fn none_reasons_drop_the_reading() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::NothingMeasured);
        let s = m.snapshot(T0 + MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::None);
        assert_eq!(s.none_reason, Some(NoneReason::NothingMeasured));
        assert_eq!(s.ring, None);
        assert!(s.windows.is_empty());

        let mut n = fresh();
        n.finish(T0, Outcome::NoLogin);
        let s = n.snapshot(T0);
        assert_eq!(s.none_reason, Some(NoneReason::NotConnected));
        // Sem login não houve requisição: pode reler o arquivo logo.
        assert!(n.should_attempt(T0));
    }

    #[test]
    fn not_installed_keeps_the_reading_and_does_not_count_as_attempt() {
        let mut m = ProviderMachine::new("codex", Saved::default());
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::NotInstalled);
        let s = m.snapshot(T0 + MIN_INTERVAL_MS);
        assert_eq!(s.provider, "codex");
        assert_eq!(s.status, ProviderStatus::None);
        assert_eq!(s.none_reason, Some(NoneReason::NotInstalled));
        assert_eq!(s.ring, None);
        // Não houve consulta: pode procurar o programa de novo na hora.
        assert!(m.should_attempt(T0 + MIN_INTERVAL_MS));
        // A leitura continua guardada e volta como antiga numa falha seguinte.
        assert!(m.saved().reading.is_some());
        m.finish(T0 + 2 * MIN_INTERVAL_MS, Outcome::Failed);
        assert_eq!(
            m.snapshot(T0 + 2 * MIN_INTERVAL_MS).status,
            ProviderStatus::Stale
        );
    }

    #[test]
    fn codex_ring_uses_primary_then_secondary() {
        let mut r = reading(T0);
        for (w, id) in r.windows.iter_mut().zip(["secondary", "primary"]) {
            w.id = id.into();
        }
        assert_eq!(r.ring_window().unwrap().id, "primary");
        r.windows.retain(|w| w.id == "secondary");
        assert_eq!(r.ring_window().unwrap().id, "secondary");
    }

    /// Spec 013: o anel de fora é a semana, só quando o principal é a sessão.
    #[test]
    fn outer_ring_is_the_week_around_the_session() {
        let r = reading(T0);
        assert_eq!(r.outer_window().unwrap().id, "seven_day");
        let mut codex = reading(T0);
        for (w, id) in codex.windows.iter_mut().zip(["primary", "secondary"]) {
            w.id = id.into();
        }
        assert_eq!(codex.outer_window().unwrap().id, "secondary");
        // Só a semana (o principal já é ela), Grok ou Codex Free: nenhum.
        let mut week_only = reading(T0);
        week_only.windows.remove(0);
        assert!(week_only.outer_window().is_none());
        let mut session_only = reading(T0);
        session_only.windows.truncate(1);
        assert!(session_only.outer_window().is_none());
        let mut grok = reading(T0);
        grok.windows = vec![UsageWindow {
            id: "period".into(),
            label: "Semana".into(),
            percent: 40.0,
            resets_at: None,
            expired: false,
        }];
        assert!(grok.outer_window().is_none());
    }

    #[test]
    fn snapshot_carries_both_rings_and_drops_them_without_data() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        let s = m.snapshot(T0);
        assert_eq!(s.ring.as_ref().unwrap().percent, 37.0);
        let outer = s.outer_ring.expect("anel da semana");
        assert_eq!((outer.label.as_str(), outer.percent), ("Semana", 12.0));
        let json = serde_json::to_value(m.snapshot(T0)).unwrap();
        assert_eq!(json["outerRing"]["percent"], 12.0);
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::NoLogin);
        assert_eq!(m.snapshot(T0 + MIN_INTERVAL_MS).outer_ring, None);
    }

    #[test]
    fn ring_falls_back_to_weekly_then_first_window() {
        let mut r = reading(T0);
        r.windows.remove(0);
        assert_eq!(r.ring_window().unwrap().id, "seven_day");
        r.windows = vec![UsageWindow {
            id: "seven_day_opus".into(),
            label: "Semana (Opus)".into(),
            percent: 4.0,
            resets_at: None,
            expired: false,
        }];
        assert_eq!(r.ring_window().unwrap().id, "seven_day_opus");
    }

    #[test]
    fn saved_state_survives_reopening() {
        let dir = std::env::temp_dir().join(format!("ai-notch-provider-{}", std::process::id()));
        let path = dir.join("providers").join("claude.json");
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(
            T0 + MIN_INTERVAL_MS,
            Outcome::RateLimited(Some(30 * MINUTE_MS)),
        );
        store_saved(&path, &m.saved()).unwrap();

        let reopened = ProviderMachine::new("claude", load_saved(&path));
        let now = T0 + MIN_INTERVAL_MS + MINUTE_MS;
        assert_eq!(reopened.snapshot(now).status, ProviderStatus::Backoff);
        assert!(
            !reopened.should_attempt(now),
            "reabrir não fura o Retry-After"
        );

        let text = fs::read_to_string(&path).unwrap().to_lowercase();
        for forbidden in ["token", "email", "e-mail", "account"] {
            assert!(
                !text.contains(forbidden),
                "arquivo guardado contém {forbidden}"
            );
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_state_survives_reopening() {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-provider-all-{}", std::process::id()));
        let path = dir.join("claude.json");
        let cases: Vec<(Vec<Outcome>, ProviderStatus)> = vec![
            (vec![Outcome::Read(reading(T0))], ProviderStatus::Ok),
            (
                vec![Outcome::Read(reading(T0)), Outcome::AuthFailed],
                ProviderStatus::NeedsAuth,
            ),
            (vec![Outcome::NothingMeasured], ProviderStatus::None),
            (vec![Outcome::NoLogin], ProviderStatus::None),
            (vec![Outcome::NotInstalled], ProviderStatus::None),
            (vec![Outcome::Failed], ProviderStatus::Error),
            (
                vec![Outcome::Read(reading(T0)), Outcome::Failed],
                ProviderStatus::Stale,
            ),
        ];
        for (outcomes, expected) in cases {
            let mut m = fresh();
            for o in outcomes {
                m.finish(T0, o);
            }
            store_saved(&path, &m.saved()).unwrap();
            let reopened = ProviderMachine::new("claude", load_saved(&path));
            assert_eq!(reopened.snapshot(T0 + MINUTE_MS).status, expected);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn clock_in_the_past_or_huge_retry_after_never_lock_readings() {
        let mut m = fresh();
        m.finish(T0, Outcome::RateLimited(Some(10 * 24 * 60 * MINUTE_MS)));
        assert_eq!(m.snapshot(T0).retry_at, Some(T0 + MAX_BACKOFF_MS));
        assert!(m.should_attempt(T0 + MAX_BACKOFF_MS));

        // Relógio voltou 3 dias depois de uma tentativa: não espera 3 dias.
        let mut back = fresh();
        back.finish(T0, Outcome::Failed);
        let earlier = T0 - 3 * 24 * 60 * MINUTE_MS;
        assert!(back.should_attempt(earlier));
        back.finish(earlier, Outcome::Failed);
        assert!(!back.should_attempt(earlier + MINUTE_MS));

        // `retry_at` guardado no futuro distante é ignorado.
        let saved = Saved {
            retry_at: Some(T0 + 30 * 24 * 60 * MINUTE_MS),
            ..Saved::default()
        };
        assert!(ProviderMachine::new("claude", saved).should_attempt(T0));
    }

    #[test]
    fn starting_is_reported_until_the_first_attempt() {
        let mut m = fresh();
        assert!(m.is_starting());
        m.finish(T0, Outcome::Failed);
        assert!(!m.is_starting());
    }

    #[test]
    fn unreadable_saved_file_counts_as_empty() {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-provider-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("claude.json");
        fs::write(&path, b"{ quebrado").unwrap();
        assert_eq!(load_saved(&path), Saved::default());
        assert_eq!(load_saved(&dir.join("nao-existe.json")), Saved::default());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn disconnected_ai_hides_after_the_theme_time_and_only_without_login() {
        let mut m = fresh();
        m.set_hide_after(3 * MINUTE_MS);
        m.finish(T0, Outcome::NoLogin);
        assert!(!m.snapshot(T0).hidden, "\"!\" à mostra no começo");
        // As tentativas seguintes sem login não reiniciam a conta.
        m.finish(T0 + 30_000, Outcome::NoLogin);
        assert!(!m.snapshot(T0 + 3 * MINUTE_MS - 1).hidden);
        assert!(m.snapshot(T0 + 3 * MINUTE_MS).hidden);
        // Entrou na conta: volta na próxima leitura.
        m.finish(
            T0 + 4 * MINUTE_MS,
            Outcome::Read(reading(T0 + 4 * MINUTE_MS)),
        );
        assert!(!m.snapshot(T0 + 4 * MINUTE_MS).hidden);
        // Caiu de novo: a conta recomeça dali.
        let t = T0 + 10 * MINUTE_MS;
        m.finish(t, Outcome::NoLogin);
        assert!(!m.snapshot(t + 2 * MINUTE_MS).hidden);
        assert!(m.snapshot(t + 3 * MINUTE_MS).hidden);

        // O CLI respondeu "sem conta" (Grok, spec 012; Codex, spec 013):
        // mesma regra, e conta para os 5 minutos.
        let mut cli = ProviderMachine::new("codex", Saved::default());
        cli.set_hide_after(3 * MINUTE_MS);
        cli.finish(T0, Outcome::SignedOut);
        let s = cli.snapshot(T0);
        assert_eq!(s.none_reason, Some(NoneReason::NotConnected));
        assert!(!s.hidden);
        assert!(cli.snapshot(T0 + 3 * MINUTE_MS).hidden);
        assert!(!cli.should_attempt(T0 + MIN_INTERVAL_MS - 1));

        // Login vencido nunca some (FR-010).
        let mut v = fresh();
        v.finish(T0, Outcome::AuthFailed);
        assert!(!v.snapshot(T0 + 60 * MINUTE_MS).hidden);

        // Tempo zero: some já na primeira tentativa.
        let mut z = fresh();
        z.set_hide_after(0);
        z.finish(T0, Outcome::NoLogin);
        assert!(z.snapshot(T0).hidden);

        // Ao reabrir com o estado guardado, o tempo não vem junto.
        let reopened = ProviderMachine::new("claude", m.saved());
        assert!(!reopened.snapshot(t + 60 * MINUTE_MS).hidden);
    }

    #[test]
    fn notch_rows_follow_the_shared_table_with_the_frontend() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/notch-rows-cases.json");
        let table: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        for case in table["cases"].as_array().unwrap() {
            let snapshots: Vec<ProviderSnapshot> = case["snapshots"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| ProviderSnapshot {
                    provider: match s["provider"].as_str().unwrap() {
                        "codex" => "codex",
                        "grok" => "grok",
                        "copilot" => "copilot",
                        "gemini" => "gemini",
                        _ => "claude",
                    },
                    status: match s["status"].as_str().unwrap() {
                        "ok" => ProviderStatus::Ok,
                        "stale" => ProviderStatus::Stale,
                        "needsAuth" => ProviderStatus::NeedsAuth,
                        "backoff" => ProviderStatus::Backoff,
                        "error" => ProviderStatus::Error,
                        _ => ProviderStatus::None,
                    },
                    none_reason: match s["noneReason"].as_str() {
                        Some("notConnected") => Some(NoneReason::NotConnected),
                        Some("nothingMeasured") => Some(NoneReason::NothingMeasured),
                        Some("notInstalled") => Some(NoneReason::NotInstalled),
                        _ => None,
                    },
                    ring: None,
                    outer_ring: None,
                    windows: vec![],
                    plan: None,
                    fetched_at: None,
                    retry_at: None,
                    next_attempt_at: None,
                    hidden: s["hidden"].as_bool().unwrap_or(false),
                })
                .collect();
            let chosen: Vec<&str> = case["chosen"]
                .as_array()
                .map(|l| l.iter().filter_map(|v| v.as_str()).collect())
                .unwrap_or_else(|| crate::preferences::NOTCH_PROVIDERS.to_vec());
            assert_eq!(
                u64::from(notch_rows(&snapshots, &chosen)),
                case["rows"].as_u64().unwrap(),
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn snapshot_serializes_with_contract_names() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        let json = serde_json::to_value(m.snapshot(T0)).unwrap();
        for key in [
            "provider",
            "status",
            "noneReason",
            "ring",
            "windows",
            "plan",
            "fetchedAt",
            "retryAt",
            "nextAttemptAt",
        ] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert_eq!(json["status"], "ok");
        assert_eq!(json["windows"][0]["resetsAt"], T0 + 60 * MINUTE_MS);
        assert_eq!(json["windows"][0]["expired"], false);
        assert_eq!(json["ring"]["expired"], false);
        let later = serde_json::to_value(m.snapshot(T0 + 60 * MINUTE_MS)).unwrap();
        assert_eq!(later["ring"]["expired"], true);
    }

    #[test]
    fn reopened_needs_auth_keeps_the_last_reading_and_recomputes_expiry() {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-provider-auth-{}", std::process::id()));
        let path = dir.join("claude.json");
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::AuthFailed);
        store_saved(&path, &m.saved()).unwrap();
        let reopened = ProviderMachine::new("claude", load_saved(&path));
        let s = reopened.snapshot(T0 + 2 * MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        assert_eq!(s.ring.as_ref().map(|r| r.percent), Some(37.0));
        assert_eq!(s.windows.len(), 2);
        assert!(reopened.snapshot(T0 + 60 * MINUTE_MS).ring.unwrap().expired);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn state_saved_by_v0_3_0_without_expired_still_loads() {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-provider-old-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("claude.json");
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        let mut json = serde_json::to_value(m.saved()).unwrap();
        for w in json["reading"]["windows"].as_array_mut().unwrap() {
            w.as_object_mut().unwrap().remove("expired");
        }
        fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
        let reopened = ProviderMachine::new("claude", load_saved(&path));
        assert_eq!(reopened.snapshot(T0).status, ProviderStatus::Ok);
        assert_eq!(reopened.snapshot(T0).windows.len(), 2);
        fs::remove_dir_all(&dir).unwrap();
    }
}
