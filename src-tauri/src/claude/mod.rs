//! Provedor Claude (spec 003): uma tentativa de leitura.
//!
//! A lógica fica nos módulos puros: `credentials` (login, só leitura),
//! `response` (formato da resposta), `client` (HTTP) e `crate::provider`
//! (estados). O laço, a gravação e os avisos às janelas ficam em
//! `crate::providers`, comum aos provedores (spec 005).

pub mod client;
pub mod credentials;
pub mod renew;
pub mod response;
pub mod wsl;

use std::future::Future;
use std::path::Path;

use crate::provider::Outcome;
use credentials::{ClaudeLogin, LoginError};
use renew::Renewal;

pub const PROVIDER_ID: &str = "claude";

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

/// Código HTTP para o log (`http=429`), sem nenhum dado da conta.
pub fn http_detail(status: Option<u16>) -> String {
    format!("http={}", status.map_or("-".to_string(), |s| s.to_string()))
}

/// Uma tentativa: lê o login e, se ele for válido, consulta o consumo.
/// Com o acesso vencido (ou recusado), pede ao Claude Code que o renove e
/// lê de novo (spec 020).
pub async fn attempt(version: &str) -> (Outcome, String) {
    let Some(path) = credentials::default_path() else {
        return (Outcome::NoLogin, http_detail(None));
    };
    let fetch = |login| async move { client::fetch(&login, version).await };
    let result = attempt_with(&path, fetch, renew::run).await;
    let custom_dir = std::env::var_os("CLAUDE_CONFIG_DIR").is_some_and(|d| !d.is_empty());
    if !should_look_in_wsl(&result.0, custom_dir) {
        return result;
    }
    match wsl::find().await {
        wsl::Found::Login(place) => {
            let renew = || async { wsl::renew(&place.distro).await };
            let (outcome, detail) = attempt_with(&place.file, fetch, renew).await;
            (outcome, format!("{detail} wsl=sim"))
        }
        found => without_wsl_login(&found, result),
    }
}

/// O WSL só entra sem login no Windows, e nunca quando o usuário disse onde
/// o login está (spec 024, FR-001).
fn should_look_in_wsl(windows: &Outcome, custom_dir: bool) -> bool {
    *windows == Outcome::NoLogin && !custom_dir
}

/// Com a distribuição parada, a última leitura continua no notch, como antiga
/// (princípio III); sem login no WSL, vale o resultado do Windows.
fn without_wsl_login(found: &wsl::Found, windows: (Outcome, String)) -> (Outcome, String) {
    match found {
        wsl::Found::Stopped => (Outcome::Failed, "http=- wsl=parado".to_string()),
        _ => windows,
    }
}

/// Lê o login e, se ele for válido, consulta o consumo. Um login vencido ou
/// de outro emissor nunca vai para a rede (FR-003 da spec 003).
async fn read_and_fetch<F, FF>(path: &Path, fetch: &F) -> (Outcome, Option<u16>)
where
    F: Fn(ClaudeLogin) -> FF,
    FF: Future<Output = (Outcome, Option<u16>)>,
{
    match credentials::read_in_time(path, client::now_ms()).await {
        Ok(login) => fetch(login).await,
        Err(error) => (outcome_for_login_error(&error), None),
    }
}

/// `attempt` com a consulta e a renovação trocáveis, para os testes.
pub async fn attempt_with<F, FF, R, RF>(path: &Path, fetch: F, renew: R) -> (Outcome, String)
where
    F: Fn(ClaudeLogin) -> FF,
    FF: Future<Output = (Outcome, Option<u16>)>,
    R: FnOnce() -> RF,
    RF: Future<Output = Renewal>,
{
    let (outcome, status) = read_and_fetch(path, &fetch).await;
    if outcome != Outcome::AuthFailed {
        return (outcome, http_detail(status));
    }
    let mut renewal = renew().await;
    let (outcome, status) = if renewal == Renewal::Ran {
        read_and_fetch(path, &fetch).await
    } else {
        (outcome, status)
    };
    if renewal == Renewal::Ran && outcome == Outcome::AuthFailed {
        // Rodou e saiu bem, mas o acesso continuou recusado.
        renewal = Renewal::NoEffect;
    }
    (
        outcome,
        format!("{} {}", http_detail(status), renewal.detail()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn wsl_is_only_used_without_a_windows_login_or_a_chosen_folder() {
        assert!(should_look_in_wsl(&Outcome::NoLogin, false));
        assert!(!should_look_in_wsl(&Outcome::NoLogin, true));
        for outcome in [
            Outcome::AuthFailed,
            Outcome::Failed,
            Outcome::NothingMeasured,
        ] {
            assert!(!should_look_in_wsl(&outcome, false), "{outcome:?}");
        }
    }

    #[test]
    fn a_stopped_wsl_keeps_the_last_reading_as_old() {
        let windows = (Outcome::NoLogin, "http=-".to_string());
        assert_eq!(
            without_wsl_login(&wsl::Found::Stopped, windows.clone()),
            (Outcome::Failed, "http=- wsl=parado".to_string())
        );
        assert_eq!(
            without_wsl_login(&wsl::Found::Nothing, windows.clone()),
            windows
        );
    }

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn login_file(name: &str, expires_at: i64) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-claude-att-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("credentials.sample.json");
        write_login(&file, expires_at);
        file
    }

    fn write_login(file: &Path, expires_at: i64) {
        let json = format!(
            r#"{{"claudeAiOauth":{{"accessToken":"sk-ant-oat01-FIXTURE","expiresAt":{expires_at},"subscriptionType":"pro"}}}}"#
        );
        std::fs::write(file, json).unwrap();
    }

    const HOUR: i64 = 3_600_000;

    #[test]
    fn expired_access_is_renewed_by_claude_code_and_read_again() {
        let file = login_file("renova", client::now_ms() - HOUR);
        let fetched = std::cell::Cell::new(0);
        let (outcome, detail) = block(attempt_with(
            &file,
            |_| {
                fetched.set(fetched.get() + 1);
                async { (Outcome::NothingMeasured, Some(200)) }
            },
            || {
                // O Claude Code grava o acesso novo; o AI Notch só lê.
                write_login(&file, client::now_ms() + 8 * HOUR);
                async { Renewal::Ran }
            },
        ));
        assert_eq!(outcome, Outcome::NothingMeasured);
        assert_eq!(fetched.get(), 1, "o acesso vencido nunca vai para a rede");
        assert_eq!(detail, "http=200 renovacao=ok");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn without_renewal_the_expired_login_keeps_asking_for_login() {
        let file = login_file("sem", client::now_ms() - HOUR);
        for renewal in [Renewal::Failed, Renewal::NotFound, Renewal::Waiting] {
            let (outcome, detail) = block(attempt_with(
                &file,
                |_| async { panic!("acesso vencido não vai para a rede") },
                move || async move { renewal },
            ));
            assert_eq!(outcome, Outcome::AuthFailed);
            assert_eq!(detail, format!("http=- {}", renewal.detail()));
        }
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_renewal_that_changes_nothing_is_named_in_the_log() {
        let file = login_file("sem-efeito", client::now_ms() - HOUR);
        let (outcome, detail) = block(attempt_with(
            &file,
            |_| async { panic!("acesso vencido não vai para a rede") },
            || async { Renewal::Ran },
        ));
        assert_eq!(outcome, Outcome::AuthFailed);
        assert_eq!(detail, "http=- renovacao=sem-efeito");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_refused_access_also_tries_the_renewal_once() {
        let file = login_file("recusado", client::now_ms() + HOUR);
        let calls = std::cell::Cell::new(0);
        let (outcome, detail) = block(attempt_with(
            &file,
            |_| {
                calls.set(calls.get() + 1);
                let first = calls.get() == 1;
                async move {
                    if first {
                        (Outcome::AuthFailed, Some(401))
                    } else {
                        (Outcome::NothingMeasured, Some(200))
                    }
                }
            },
            || async { Renewal::Ran },
        ));
        assert_eq!(outcome, Outcome::NothingMeasured);
        assert_eq!(calls.get(), 2);
        assert_eq!(detail, "http=200 renovacao=ok");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_valid_login_never_runs_claude_code() {
        let file = login_file("valido", client::now_ms() + HOUR);
        let (_, detail) = block(attempt_with(
            &file,
            |_| async { (Outcome::Failed, Some(500)) },
            || async { panic!("não renova com o acesso válido") },
        ));
        assert_eq!(detail, "http=500");
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn http_detail_has_only_the_code() {
        assert_eq!(http_detail(Some(429)), "http=429");
        assert_eq!(http_detail(None), "http=-");
    }
}
