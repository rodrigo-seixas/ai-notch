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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub id: String,
    pub label: String,
    pub percent: f64,
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub fetched_at: i64,
    pub plan: Option<String>,
    pub windows: Vec<UsageWindow>,
}

impl Reading {
    /// Janela do anel: 5 horas; sem ela, a semanal; sem as duas, a primeira.
    pub fn ring_window(&self) -> Option<&UsageWindow> {
        self.windows
            .iter()
            .find(|w| w.id == "five_hour")
            .or_else(|| self.windows.iter().find(|w| w.id == "seven_day"))
            .or_else(|| self.windows.first())
    }
}

/// Resultado de uma tentativa de leitura (data-model.md, `Outcome`).
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Read(Reading),
    NothingMeasured,
    NoLogin,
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
}

/// Retrato para o frontend (contracts/provider-snapshot.md).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSnapshot {
    pub provider: &'static str,
    pub status: ProviderStatus,
    pub none_reason: Option<NoneReason>,
    pub ring: Option<Ring>,
    pub windows: Vec<UsageWindow>,
    pub plan: Option<String>,
    pub fetched_at: Option<i64>,
    pub retry_at: Option<i64>,
    pub next_attempt_at: Option<i64>,
}

/// Estado que muda com as tentativas (sem o "envelhecimento", calculado no retrato).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Base {
    /// Ainda não houve tentativa nesta execução nem leitura guardada.
    Starting,
    Ok,
    Failed,
    NeedsAuth,
    Backoff,
    None(NoneReason),
}

/// Máquina pura do provedor (data-model.md, `ProviderMachine`).
#[derive(Debug, Clone)]
pub struct ProviderMachine {
    provider: &'static str,
    base: Base,
    reading: Option<Reading>,
    last_attempt: Option<i64>,
    retry_at: Option<i64>,
}

impl ProviderMachine {
    pub fn new(provider: &'static str, saved: Saved) -> Self {
        let base = if saved.retry_at.is_some() {
            Base::Backoff
        } else if saved.reading.is_some() {
            Base::Ok
        } else {
            Base::Starting
        };
        Self {
            provider,
            base,
            reading: saved.reading,
            last_attempt: saved.last_attempt,
            retry_at: saved.retry_at,
        }
    }

    /// Momento da próxima tentativa permitida.
    pub fn next_attempt_at(&self) -> i64 {
        let after_interval = self.last_attempt.map_or(0, |t| t + MIN_INTERVAL_MS);
        after_interval.max(self.retry_at.unwrap_or(0))
    }

    /// Pode tentar agora? Nunca antes de 5 min da última tentativa nem antes
    /// do fim do `Retry-After` (FR-005, FR-006).
    pub fn should_attempt(&self, now: i64) -> bool {
        now >= self.next_attempt_at()
    }

    /// Registra o resultado de uma tentativa (tabela de transições do data-model.md).
    pub fn finish(&mut self, now: i64, outcome: Outcome) {
        // Sem login não houve requisição: não conta para o intervalo mínimo.
        if outcome != Outcome::NoLogin {
            self.last_attempt = Some(now);
        }
        match outcome {
            Outcome::Read(reading) => {
                self.base = Base::Ok;
                self.reading = Some(reading);
                self.retry_at = None;
            }
            Outcome::NothingMeasured => {
                self.base = Base::None(NoneReason::NothingMeasured);
                self.reading = None;
                self.retry_at = None;
            }
            Outcome::NoLogin => {
                self.base = Base::None(NoneReason::NotConnected);
                self.reading = None;
                self.retry_at = None;
            }
            Outcome::AuthFailed => {
                self.base = Base::NeedsAuth;
                self.retry_at = None;
            }
            Outcome::RateLimited(retry_after) => {
                let wait = retry_after
                    .unwrap_or(DEFAULT_BACKOFF_MS)
                    .max(MIN_INTERVAL_MS);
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
                if self.retry_at.is_some_and(|t| now < t) {
                    (ProviderStatus::Backoff, None)
                } else if self.reading.is_some() {
                    (ProviderStatus::Stale, None)
                } else {
                    (ProviderStatus::Error, None)
                }
            }
            Base::None(reason) => (ProviderStatus::None, Some(reason)),
        };
        let reading = match status {
            ProviderStatus::None => None,
            _ => self.reading.as_ref(),
        };
        // O anel só aparece quando há leitura e o estado não é de login.
        let ring = match status {
            ProviderStatus::Ok | ProviderStatus::Stale | ProviderStatus::Backoff => {
                reading.and_then(|r| r.ring_window()).map(|w| Ring {
                    label: w.label.clone(),
                    percent: w.percent,
                })
            }
            _ => None,
        };
        ProviderSnapshot {
            provider: self.provider,
            status,
            none_reason,
            ring,
            windows: reading.map(|r| r.windows.clone()).unwrap_or_default(),
            plan: reading.and_then(|r| r.plan.clone()),
            fetched_at: reading.map(|r| r.fetched_at),
            retry_at: if status == ProviderStatus::Backoff {
                self.retry_at
            } else {
                None
            },
            next_attempt_at: Some(self.next_attempt_at()),
        }
    }

    pub fn saved(&self) -> Saved {
        Saved {
            version: 1,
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
                },
                UsageWindow {
                    id: "seven_day".into(),
                    label: "Semana".into(),
                    percent: 12.0,
                    resets_at: None,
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
                percent: 37.0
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
    fn auth_failure_is_needs_auth_without_ring() {
        let mut m = fresh();
        m.finish(T0, Outcome::Read(reading(T0)));
        m.finish(T0 + MIN_INTERVAL_MS, Outcome::AuthFailed);
        let s = m.snapshot(T0 + MIN_INTERVAL_MS);
        assert_eq!(s.status, ProviderStatus::NeedsAuth);
        assert_eq!(s.ring, None);
        // A leitura antiga fica para o card dizer a idade.
        assert_eq!(s.fetched_at, Some(T0));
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
    fn ring_falls_back_to_weekly_then_first_window() {
        let mut r = reading(T0);
        r.windows.remove(0);
        assert_eq!(r.ring_window().unwrap().id, "seven_day");
        r.windows = vec![UsageWindow {
            id: "seven_day_opus".into(),
            label: "Semana (Opus)".into(),
            percent: 4.0,
            resets_at: None,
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
    }
}
