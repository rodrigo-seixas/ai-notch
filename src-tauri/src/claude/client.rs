//! Requisição ao endpoint de consumo do Claude (spec 003, FR-004, FR-006).
//!
//! Host fixo, sem redirecionamento (um 3xx nunca leva o token a outro lugar),
//! tempo limite de 15 s. Corpo de resposta de erro e cabeçalhos da requisição
//! nunca são registrados.

use std::time::Duration;

use time::OffsetDateTime;
use time::macros::format_description;

use super::credentials::ClaudeLogin;
use super::response;
use crate::provider::Outcome;

pub const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
pub const TIMEOUT: Duration = Duration::from_secs(15);

/// `Retry-After` em segundos ou em data HTTP → espera em ms a partir de `now`.
pub fn parse_retry_after(value: &str, now_ms: i64) -> Option<i64> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<i64>() {
        return (seconds >= 0).then(|| seconds.saturating_mul(1000));
    }
    // IMF-fixdate: "Sun, 06 Nov 1994 08:49:37 GMT".
    let format = format_description!(
        "[weekday repr:short], [day] [month repr:short] [year] [hour]:[minute]:[second] GMT"
    );
    let at = time::PrimitiveDateTime::parse(value, &format)
        .ok()?
        .assume_utc();
    let at_ms = i64::try_from(at.unix_timestamp_nanos() / 1_000_000).ok()?;
    Some((at_ms - now_ms).max(0))
}

/// Traduz a resposta HTTP para o resultado da máquina (contracts/claude-usage.md).
pub fn outcome_for(
    status: u16,
    retry_after: Option<&str>,
    body: &[u8],
    now_ms: i64,
    plan: Option<String>,
) -> Outcome {
    match status {
        200 => response::parse(body, now_ms, plan),
        401 | 403 => Outcome::AuthFailed,
        429 => Outcome::RateLimited(retry_after.and_then(|v| parse_retry_after(v, now_ms))),
        _ => Outcome::Failed,
    }
}

pub fn now_ms() -> i64 {
    i64::try_from(OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000).unwrap_or(0)
}

fn build_client(version: &str, timeout: Duration) -> Option<reqwest::Client> {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // Mesmo provedor de criptografia que o tauri-plugin-updater instala
        // (o aviso de obsoleto é sobre algoritmos pós-quânticos, que o ring
        // não tem; trocar de provedor aumentaria o binário).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    reqwest::Client::builder()
        .user_agent(format!("ai-notch/{version}"))
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()
}

/// Faz a leitura em `url` (fixa em `USAGE_URL` no app; trocada só nos testes).
pub async fn fetch_at(
    url: &str,
    login: &ClaudeLogin,
    version: &str,
    timeout: Duration,
) -> (Outcome, Option<u16>) {
    let Some(client) = build_client(version, timeout) else {
        return (Outcome::Failed, None);
    };
    let sent = client
        .get(url)
        .bearer_auth(login.token.expose())
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("accept", "application/json")
        .send()
        .await;
    let Ok(resp) = sent else {
        return (Outcome::Failed, None);
    };
    let status = resp.status().as_u16();
    let retry_after = resp
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let body = if status == 200 {
        match resp.bytes().await {
            Ok(b) => b.to_vec(),
            Err(_) => return (Outcome::Failed, Some(status)),
        }
    } else {
        Vec::new()
    };
    let outcome = outcome_for(
        status,
        retry_after.as_deref(),
        &body,
        now_ms(),
        login.plan.clone(),
    );
    (outcome, Some(status))
}

pub async fn fetch(login: &ClaudeLogin, version: &str) -> (Outcome, Option<u16>) {
    fetch_at(USAGE_URL, login, version, TIMEOUT).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::credentials;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    const NOW: i64 = 1_767_000_000_000;

    #[test]
    fn retry_after_in_seconds_and_http_date() {
        assert_eq!(parse_retry_after("120", NOW), Some(120_000));
        assert_eq!(parse_retry_after(" 0 ", NOW), Some(0));
        assert_eq!(parse_retry_after("-5", NOW), None);
        assert_eq!(parse_retry_after("amanhã", NOW), None);
        let at = NOW + 600_000;
        let date = OffsetDateTime::from_unix_timestamp(at / 1000).unwrap();
        let text = date
            .format(format_description!(
                "[weekday repr:short], [day] [month repr:short] [year] [hour]:[minute]:[second] GMT"
            ))
            .unwrap();
        assert_eq!(parse_retry_after(&text, NOW), Some(600_000));
        assert_eq!(
            parse_retry_after("Sun, 06 Nov 1994 08:49:37 GMT", NOW),
            Some(0)
        );
    }

    #[test]
    fn status_codes_map_to_outcomes() {
        assert_eq!(outcome_for(401, None, b"", NOW, None), Outcome::AuthFailed);
        assert_eq!(outcome_for(403, None, b"", NOW, None), Outcome::AuthFailed);
        assert_eq!(
            outcome_for(429, Some("60"), b"", NOW, None),
            Outcome::RateLimited(Some(60_000))
        );
        assert_eq!(
            outcome_for(429, None, b"", NOW, None),
            Outcome::RateLimited(None)
        );
        assert_eq!(outcome_for(500, None, b"", NOW, None), Outcome::Failed);
        assert_eq!(outcome_for(302, None, b"", NOW, None), Outcome::Failed);
        assert!(matches!(
            outcome_for(200, None, br#"{"five_hour":{"utilization":5}}"#, NOW, None),
            Outcome::Read(_)
        ));
    }

    fn login() -> ClaudeLogin {
        let json = r#"{"claudeAiOauth":{"accessToken":"sk-ant-oat01-FIXTURE","expiresAt":4102444800000,"subscriptionType":"max"}}"#;
        credentials::parse(json.as_bytes(), NOW).ok().unwrap()
    }

    /// Servidor HTTP falso: responde uma vez e devolve a requisição recebida.
    fn serve(response: &'static str) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/oauth/usage", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let _ = tx.send(String::from_utf8_lossy(&buf[..n]).to_string());
            let _ = stream.write_all(response.as_bytes());
        });
        (url, rx)
    }

    fn run(response: &'static str) -> (Outcome, Option<u16>, String) {
        let (url, rx) = serve(response);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (outcome, status) = rt.block_on(fetch_at(&url, &login(), "0.3.0", TIMEOUT));
        (outcome, status, rx.recv().unwrap_or_default())
    }

    #[test]
    fn ok_response_sends_the_expected_headers() {
        let body = r#"{"five_hour":{"utilization":37.0,"resets_at":null}}"#;
        let resp: &'static str = Box::leak(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .into_boxed_str(),
        );
        let (outcome, status, request) = run(resp);
        assert_eq!(status, Some(200));
        assert!(matches!(outcome, Outcome::Read(ref r) if r.windows[0].percent == 37.0));
        let request = request.to_lowercase();
        assert!(request.starts_with("get /api/oauth/usage"));
        assert!(request.contains("authorization: bearer sk-ant-oat01-fixture"));
        assert!(request.contains("anthropic-beta: oauth-2025-04-20"));
        assert!(request.contains("user-agent: ai-notch/0.3.0"));
    }

    #[test]
    fn unauthorized_and_forbidden_need_auth() {
        let (o, ..) =
            run("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(o, Outcome::AuthFailed);
        let (o, ..) =
            run("HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(o, Outcome::AuthFailed);
    }

    #[test]
    fn too_many_requests_reads_retry_after() {
        let (o, ..) = run(
            "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 900\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(o, Outcome::RateLimited(Some(900_000)));
    }

    #[test]
    fn server_error_and_redirect_are_failures_and_redirect_is_not_followed() {
        let (o, ..) = run(
            "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        assert_eq!(o, Outcome::Failed);
        let (o, status, _) = run(
            "HTTP/1.1 302 Found\r\nLocation: http://example.invalid/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        assert_eq!((o, status), (Outcome::Failed, Some(302)));
    }

    #[test]
    fn slow_server_times_out_as_failure() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/oauth/usage", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (_stream, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_secs(2));
        });
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (o, status) = rt.block_on(fetch_at(
            &url,
            &login(),
            "0.3.0",
            Duration::from_millis(200),
        ));
        assert_eq!((o, status), (Outcome::Failed, None));
    }

    #[test]
    fn no_server_is_a_network_failure() {
        // Porta fechada: conexão recusada.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/oauth/usage", listener.local_addr().unwrap());
        drop(listener);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (o, status) = rt.block_on(fetch_at(&url, &login(), "0.3.0", TIMEOUT));
        assert_eq!((o, status), (Outcome::Failed, None));
    }
}
