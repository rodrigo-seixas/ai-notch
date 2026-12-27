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

/// Uma tentativa: lê o login e, se ele for válido, consulta o consumo.
async fn attempt(version: &str) -> (Outcome, Option<u16>) {
    let now = client::now_ms();
    let Some(path) = credentials::default_path() else {
        return (Outcome::NoLogin, None);
    };
    match credentials::read(&path, now) {
        Ok(login) => client::fetch(&login, version).await,
        // Sem login: nada vai para a rede.
        Err(LoginError::Missing) => (Outcome::NoLogin, None),
        // Vencido ou de outro emissor: nunca é enviado (FR-003).
        Err(LoginError::Expired | LoginError::WrongIssuer) => (Outcome::AuthFailed, None),
        // Arquivo pela metade: tenta de novo depois, sem virar `needsAuth`.
        Err(LoginError::Unreadable) => (Outcome::Failed, None),
    }
}

fn snapshot_of<R: Runtime>(app: &AppHandle<R>) -> Option<ProviderSnapshot> {
    let rt = app.try_state::<Mutex<ClaudeRuntime>>()?;
    let snap = rt.lock().unwrap().machine.snapshot(client::now_ms());
    Some(snap)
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
                    rt.log_attempt(now, &describe(&outcome, status));
                    rt.machine.finish(now, outcome);
                    rt.save();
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

#[tauri::command]
pub fn get_provider_snapshot(runtime: State<'_, Mutex<ClaudeRuntime>>) -> ProviderSnapshot {
    runtime.lock().unwrap().machine.snapshot(client::now_ms())
}

/// Linha da tela de Configurações (FR-017).
pub fn current_snapshot<R: Runtime>(app: &AppHandle<R>) -> Option<ProviderSnapshot> {
    snapshot_of(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_line_never_carries_account_data() {
        let line = describe(&Outcome::RateLimited(Some(1000)), Some(429));
        assert_eq!(line, "aguardar http=429");
        assert_eq!(describe(&Outcome::NoLogin, None), "sem-login http=-");
    }
}
