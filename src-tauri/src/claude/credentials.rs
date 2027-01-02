//! Login do Claude Code, só leitura (spec 003, FR-001 a FR-003).
//!
//! Formato: `specs/003-provedor-claude/contracts/claude-usage.md`. Este módulo
//! nunca grava, move ou apaga o arquivo, nunca usa o token de renovação e
//! nunca expõe o token: `AccessToken` não implementa `Debug`, `Display`,
//! `Clone` nem `Serialize`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Prefixo do token de acesso OAuth da Anthropic (research.md R3).
pub const TOKEN_PREFIX: &str = "sk-ant-oat";
/// Folga para não mandar um token que vence no caminho.
pub const EXPIRY_MARGIN_MS: i64 = 60_000;
pub const FILE_NAME: &str = ".credentials.json";

/// O token, embrulhado para não vazar por `{:?}` ou por serialização.
pub struct AccessToken(String);

impl AccessToken {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

pub struct ClaudeLogin {
    pub token: AccessToken,
    pub plan: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoginError {
    /// Arquivo ou objeto `claudeAiOauth` ausente: Claude não conectado.
    Missing,
    Expired,
    WrongIssuer,
    /// Arquivo ilegível (por exemplo, sendo escrito agora): falha transitória.
    Unreadable,
}

#[derive(Deserialize)]
struct File {
    #[serde(rename = "claudeAiOauth")]
    oauth: Option<OAuth>,
}

#[derive(Deserialize)]
struct OAuth {
    #[serde(rename = "accessToken")]
    access_token: Option<String>,
    #[serde(rename = "expiresAt")]
    expires_at: Option<serde_json::Value>,
    #[serde(rename = "subscriptionType")]
    subscription_type: Option<String>,
}

/// Onde o Claude Code guarda o login: `CLAUDE_CONFIG_DIR` ou `~/.claude`.
pub fn credentials_path(config_dir: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    config_dir
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| home.map(|h| h.join(".claude")))
        .map(|dir| dir.join(FILE_NAME))
}

/// Caminho no computador do usuário.
pub fn default_path() -> Option<PathBuf> {
    let config_dir = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    credentials_path(config_dir, home)
}

/// "max" → "Plano Max". Só letras, números e espaço, até 20 caracteres.
pub fn plan_label(raw: &str) -> Option<String> {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '_')
        .map(|c| if c == '_' { ' ' } else { c })
        .take(20)
        .collect();
    let clean = clean.trim();
    let mut chars = clean.chars();
    let first = chars.next()?;
    Some(format!(
        "Plano {}{}",
        first.to_uppercase(),
        chars.as_str().to_lowercase()
    ))
}

/// Interpreta o conteúdo do arquivo (separado da leitura para os testes).
pub fn parse(bytes: &[u8], now_ms: i64) -> Result<ClaudeLogin, LoginError> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let file: File = serde_json::from_slice(bytes).map_err(|_| LoginError::Unreadable)?;
    let oauth = file.oauth.ok_or(LoginError::Missing)?;
    let token = oauth.access_token.ok_or(LoginError::Missing)?;
    if !token.starts_with(TOKEN_PREFIX) {
        return Err(LoginError::WrongIssuer);
    }
    let expires_at = oauth
        .expires_at
        .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
        .ok_or(LoginError::Expired)?;
    if expires_at - EXPIRY_MARGIN_MS <= now_ms {
        return Err(LoginError::Expired);
    }
    Ok(ClaudeLogin {
        token: AccessToken(token),
        plan: oauth.subscription_type.as_deref().and_then(plan_label),
    })
}

/// Lê o login. Só `std::fs::read`: nada é gravado (FR-002).
pub fn read(path: &Path, now_ms: i64) -> Result<ClaudeLogin, LoginError> {
    match std::fs::read(path) {
        Ok(bytes) => parse(&bytes, now_ms),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(LoginError::Missing),
        Err(_) => Err(LoginError::Unreadable),
    }
}

/// Tempo limite de uma leitura: a pasta do WSL é de rede e pode não responder
/// (spec 024, FR-008).
const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// `read` fora do laço de leitura, com tempo limite: um arquivo que não
/// responde vale como ilegível, e as outras IAs seguem.
pub async fn read_in_time(path: &Path, now_ms: i64) -> Result<ClaudeLogin, LoginError> {
    let path = path.to_path_buf();
    let task = tokio::task::spawn_blocking(move || read(&path, now_ms));
    match tokio::time::timeout(READ_TIMEOUT, task).await {
        Ok(Ok(result)) => result,
        _ => Err(LoginError::Unreadable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_767_000_000_000;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/claude")
            .join(name)
    }

    #[test]
    fn valid_login_gives_token_and_plan() {
        let login = read(&fixture("credentials.sample.json"), NOW).unwrap();
        assert!(login.token.expose().starts_with(TOKEN_PREFIX));
        assert_eq!(login.plan.as_deref(), Some("Plano Max"));
    }

    #[test]
    fn expired_login_is_not_used() {
        assert_eq!(
            read(&fixture("credentials-expirado.sample.json"), NOW).err(),
            Some(LoginError::Expired)
        );
    }

    #[test]
    fn token_expiring_within_a_minute_counts_as_expired() {
        let json = format!(
            r#"{{"claudeAiOauth":{{"accessToken":"sk-ant-oat01-FIXTURE","expiresAt":{}}}}}"#,
            NOW + 30_000
        );
        assert_eq!(parse(json.as_bytes(), NOW).err(), Some(LoginError::Expired));
    }

    #[test]
    fn missing_oauth_or_file_is_not_connected() {
        assert_eq!(
            read(&fixture("credentials-sem-oauth.sample.json"), NOW).err(),
            Some(LoginError::Missing)
        );
        assert_eq!(
            read(&fixture("nao-existe.sample.json"), NOW).err(),
            Some(LoginError::Missing)
        );
    }

    #[test]
    fn garbage_is_unreadable_not_needs_auth() {
        assert_eq!(
            read(&fixture("credentials-nao-json.sample.txt"), NOW).err(),
            Some(LoginError::Unreadable)
        );
    }

    #[test]
    fn token_from_another_issuer_is_never_sent() {
        assert_eq!(
            read(&fixture("credentials-emissor-estranho.sample.json"), NOW).err(),
            Some(LoginError::WrongIssuer)
        );
    }

    #[test]
    fn path_follows_claude_config_dir_then_home() {
        assert_eq!(
            credentials_path(Some("C:/cfg".into()), Some("C:/Users/x".into())),
            Some(PathBuf::from("C:/cfg").join(FILE_NAME))
        );
        assert_eq!(
            credentials_path(Some("".into()), Some("C:/Users/x".into())),
            Some(PathBuf::from("C:/Users/x/.claude").join(FILE_NAME))
        );
        assert_eq!(credentials_path(None, None), None);
    }

    #[test]
    fn plan_label_is_sanitized() {
        assert_eq!(plan_label("pro").as_deref(), Some("Plano Pro"));
        assert_eq!(
            plan_label("team_premium").as_deref(),
            Some("Plano Team premium")
        );
        assert_eq!(plan_label("<script>").as_deref(), Some("Plano Script"));
        assert_eq!(plan_label("").as_deref(), None);
    }
}
