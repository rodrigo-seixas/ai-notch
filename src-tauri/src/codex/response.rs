//! Único lugar que conhece o formato das respostas do Codex (spec 005, FR-009).
//!
//! Contrato: `specs/005-provedor-codex/contracts/codex-app-server.md`.
//! Esquema conferido com o Codex CLI 0.180.0. Campos desconhecidos são
//! ignorados; e-mail, identificador de conta e créditos nunca são lidos (os
//! tipos abaixo nem têm esses campos).

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::claude::credentials::plan_label;
use crate::provider::{Outcome, Reading, UsageWindow};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LimitsResult {
    rate_limits: RateLimits,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RateLimits {
    #[serde(default)]
    primary: Option<Window>,
    #[serde(default)]
    secondary: Option<Window>,
    #[serde(default)]
    plan_type: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Window {
    used_percent: f64,
    #[serde(default)]
    window_duration_mins: Option<i64>,
    /// Segundos desde 1970.
    #[serde(default)]
    resets_at: Option<i64>,
}

/// Resposta de `account/read`: só se há conta ou não.
#[derive(Deserialize)]
struct AccountResult {
    #[serde(default)]
    account: Option<IgnoredAny>,
}

/// Nome da janela pela duração (research.md R5).
pub fn window_label(minutes: Option<i64>) -> String {
    match minutes {
        None => "Limite".into(),
        Some(300) => "Sessão atual (5 h)".into(),
        Some(10_080) => "Semana".into(),
        Some(40_000..=46_000) => "Mês".into(),
        Some(m) if m > 0 && m % 1440 == 0 => match m / 1440 {
            1 => "Janela de 1 dia".into(),
            d => format!("Janela de {d} dias"),
        },
        Some(m) if m > 0 && m % 60 == 0 => format!("Janela de {} h", m / 60),
        Some(m) if m > 0 => format!("Janela de {m} min"),
        Some(_) => "Limite".into(),
    }
}

fn to_window(id: &str, w: &Window) -> Option<UsageWindow> {
    if !w.used_percent.is_finite() || w.used_percent < 0.0 {
        return None;
    }
    Some(UsageWindow {
        id: id.into(),
        label: window_label(w.window_duration_mins),
        // Acima de 100 aparece como 100, como no Claude.
        percent: w.used_percent.min(100.0),
        resets_at: w
            .resets_at
            .filter(|&s| s > 0)
            .map(|s| s.saturating_mul(1000)),
        expired: false,
    })
}

/// Interpreta o `result` de `account/rateLimits/read`. `Failed` quando o
/// formato mudou ou o percentual não faz sentido: nunca vira 0% (FR-012).
pub fn parse_limits(result: &Value, fetched_at: i64) -> Outcome {
    let Ok(parsed) = LimitsResult::deserialize(result) else {
        return Outcome::Failed;
    };
    let limits = parsed.rate_limits;
    let mut windows = Vec::new();
    for (id, window) in [
        ("primary", &limits.primary),
        ("secondary", &limits.secondary),
    ] {
        if let Some(w) = window {
            match to_window(id, w) {
                Some(w) => windows.push(w),
                None => return Outcome::Failed,
            }
        }
    }
    if windows.is_empty() {
        return Outcome::NothingMeasured;
    }
    let plan = limits
        .plan_type
        .as_deref()
        .filter(|p| !p.eq_ignore_ascii_case("unknown"))
        .and_then(plan_label);
    Outcome::Read(Reading {
        fetched_at,
        plan,
        windows,
    })
}

/// `Some(true)` com conta, `Some(false)` sem conta, `None` se ilegível.
pub fn has_account(result: &Value) -> Option<bool> {
    AccountResult::deserialize(result)
        .ok()
        .map(|a| a.account.is_some())
}

/// Erro de `account/rateLimits/read` → resultado (research.md R4). A ordem
/// importa: a mensagem medida sem login ("...authentication required to read
/// rate limits") contém "rate limits", por isso esse trecho sozinho não conta.
pub fn classify_error(message: &str, has_account: Option<bool>) -> Outcome {
    // Sem conta: nunca entrou. Vira o "!" que some depois do tempo do tema,
    // como diz a spec 011 (corrigido na spec 013).
    if has_account == Some(false) {
        return Outcome::SignedOut;
    }
    let m = message.to_lowercase();
    let auth = [
        "401",
        "unauthorized",
        "authentication",
        "refresh token",
        "sign in",
    ];
    if auth.iter().any(|k| m.contains(k)) {
        return Outcome::AuthFailed;
    }
    if m.contains("429") || m.contains("too many requests") {
        return Outcome::RateLimited(None);
    }
    Outcome::Failed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codex::fixtures::{fixture_lines, response};

    const NOW: i64 = 1_767_000_000_000;

    fn limits(name: &str) -> Value {
        response(&fixture_lines(name), 2)["result"].clone()
    }

    #[test]
    fn paid_plan_has_session_and_week() {
        let Outcome::Read(r) = parse_limits(&limits("limites-pago.jsonl"), NOW) else {
            panic!("esperava leitura");
        };
        assert_eq!(r.plan.as_deref(), Some("Plano Plus"));
        assert_eq!(r.windows.len(), 2);
        assert_eq!(r.windows[0].id, "primary");
        assert_eq!(r.windows[0].label, "Sessão atual (5 h)");
        assert_eq!(r.windows[0].percent, 37.0);
        assert_eq!(r.windows[0].resets_at, Some(1_767_003_600_000));
        assert_eq!(r.windows[1].label, "Semana");
        assert_eq!(r.ring_window().unwrap().id, "primary");
    }

    #[test]
    fn free_plan_has_the_monthly_window() {
        let Outcome::Read(r) = parse_limits(&limits("limites-free.jsonl"), NOW) else {
            panic!("esperava leitura");
        };
        assert_eq!(r.plan.as_deref(), Some("Plano Free"));
        assert_eq!(r.windows.len(), 1);
        assert_eq!(r.windows[0].label, "Mês");
        assert_eq!(r.windows[0].percent, 51.0);
    }

    #[test]
    fn no_windows_is_nothing_measured() {
        assert_eq!(
            parse_limits(&limits("sem-janelas.jsonl"), NOW),
            Outcome::NothingMeasured
        );
    }

    #[test]
    fn above_one_hundred_shows_one_hundred_and_negative_is_unreadable() {
        let Outcome::Read(r) = parse_limits(&limits("acima-de-100.jsonl"), NOW) else {
            panic!("esperava leitura");
        };
        assert_eq!(r.windows[0].percent, 100.0);
        let negative = serde_json::json!({"rateLimits": {"primary": {"usedPercent": -3}}});
        assert_eq!(parse_limits(&negative, NOW), Outcome::Failed);
    }

    #[test]
    fn unknown_fields_are_ignored_and_account_data_is_never_kept() {
        let Outcome::Read(r) = parse_limits(&limits("campo-desconhecido.jsonl"), NOW) else {
            panic!("esperava leitura");
        };
        let text = serde_json::to_string(&r).unwrap();
        for sentinel in ["SINTETICO", "example.invalid"] {
            assert!(!text.contains(sentinel), "leitura guardou {sentinel}");
        }
        assert_eq!(r.plan, None, "plano `unknown` não aparece");
    }

    #[test]
    fn changed_format_is_a_failure_not_zero() {
        let changed = serde_json::json!({"limits": []});
        assert_eq!(parse_limits(&changed, NOW), Outcome::Failed);
        let text_percent = serde_json::json!({"rateLimits": {"primary": {"usedPercent": "37"}}});
        assert_eq!(parse_limits(&text_percent, NOW), Outcome::Failed);
    }

    #[test]
    fn window_names_by_duration() {
        assert_eq!(window_label(Some(43_200)), "Mês");
        assert_eq!(window_label(Some(1440)), "Janela de 1 dia");
        assert_eq!(window_label(Some(2880)), "Janela de 2 dias");
        assert_eq!(window_label(Some(120)), "Janela de 2 h");
        assert_eq!(window_label(Some(45)), "Janela de 45 min");
        assert_eq!(window_label(None), "Limite");
        assert_eq!(window_label(Some(0)), "Limite");
    }

    #[test]
    fn account_presence_only() {
        let without = response(&fixture_lines("nao-logado.jsonl"), 3)["result"].clone();
        assert_eq!(has_account(&without), Some(false));
        let with = response(&fixture_lines("conta-sentinela.jsonl"), 3)["result"].clone();
        assert_eq!(has_account(&with), Some(true));
        assert_eq!(has_account(&serde_json::json!("lixo")), None);
    }

    #[test]
    fn measured_no_login_message_is_auth_never_rate_limit() {
        let msg = "codex account authentication required to read rate limits";
        assert_eq!(classify_error(msg, Some(false)), Outcome::SignedOut);
        assert_eq!(classify_error(msg, None), Outcome::AuthFailed);
        assert_eq!(classify_error(msg, Some(true)), Outcome::AuthFailed);
    }

    #[test]
    fn expired_login_with_account_is_auth() {
        let msg = "failed to refresh token: 401 Unauthorized";
        assert_eq!(classify_error(msg, Some(true)), Outcome::AuthFailed);
    }

    #[test]
    fn too_many_requests_is_backoff() {
        assert_eq!(
            classify_error("upstream returned 429 Too Many Requests", Some(true)),
            Outcome::RateLimited(None)
        );
        assert_eq!(
            classify_error("rate limit exceeded", Some(true)),
            Outcome::Failed,
            "\"rate limit\" sozinho não é aviso de espera"
        );
    }

    #[test]
    fn network_and_old_codex_are_failures() {
        assert_eq!(
            classify_error("error sending request: connection refused", Some(true)),
            Outcome::Failed
        );
        assert_eq!(
            classify_error("Method not found", Some(true)),
            Outcome::Failed
        );
        // Uma URL com "login" ou um "refresh" qualquer não viram login vencido.
        assert_eq!(
            classify_error(
                "error sending request for https://x.invalid/login: refresh failed",
                Some(true)
            ),
            Outcome::Failed
        );
    }
}
