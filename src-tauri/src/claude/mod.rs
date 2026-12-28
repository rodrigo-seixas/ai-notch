//! Provedor Claude (spec 003): uma tentativa de leitura.
//!
//! A lógica fica nos módulos puros: `credentials` (login, só leitura),
//! `response` (formato da resposta), `client` (HTTP) e `crate::provider`
//! (estados). O laço, a gravação e os avisos às janelas ficam em
//! `crate::providers`, comum aos provedores (spec 005).

pub mod client;
pub mod credentials;
pub mod response;

use crate::provider::Outcome;
use credentials::LoginError;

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
pub async fn attempt(version: &str) -> (Outcome, String) {
    let now = client::now_ms();
    let Some(path) = credentials::default_path() else {
        return (Outcome::NoLogin, http_detail(None));
    };
    let (outcome, status) = match credentials::read(&path, now) {
        Ok(login) => client::fetch(&login, version).await,
        Err(error) => (outcome_for_login_error(&error), None),
    };
    (outcome, http_detail(status))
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
    fn http_detail_has_only_the_code() {
        assert_eq!(http_detail(Some(429)), "http=429");
        assert_eq!(http_detail(None), "http=-");
    }
}
