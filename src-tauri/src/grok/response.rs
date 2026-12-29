//! Único lugar que conhece o formato da cota do Grok (spec 012).
//!
//! Contrato: `specs/012-provedor-grok/contracts/grok-agent-stdio.md`. Formato
//! conferido com o Grok Build 1.0.122 no Windows (29/12/2026). Campos
//! desconhecidos são ignorados; e-mail, equipe, saldo pré-pago e
//! identificadores nunca são lidos (os tipos abaixo nem têm esses campos).

use serde::Deserialize;
use serde_json::Value;

use crate::claude::credentials::plan_label;
use crate::claude::response::parse_instant;
use crate::codex::response::window_label;
use crate::provider::{Outcome, Reading, UsageWindow};

#[derive(Deserialize)]
struct BillingResult {
    config: Config,
    #[serde(default, alias = "subscriptionTier")]
    subscription_tier: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    #[serde(default)]
    credit_usage_percent: Option<f64>,
    #[serde(default)]
    current_period: Option<Period>,
    #[serde(default)]
    billing_period_start: Option<String>,
    #[serde(default)]
    billing_period_end: Option<String>,
    /// Formato antigo, em centavos.
    #[serde(default)]
    monthly_limit: Option<Amount>,
    #[serde(default)]
    usage: Option<OldUsage>,
}

#[derive(Deserialize)]
struct Period {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    start: Option<String>,
    #[serde(default)]
    end: Option<String>,
}

#[derive(Deserialize)]
struct Amount {
    val: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OldUsage {
    total_used: Amount,
}

/// Percentual usado: o campo novo ou, no formato antigo, usado / limite.
/// `Ok(None)`: a conta não tem número (Heavy, limite zero). `Err`: número
/// que não faz sentido.
fn used_percent(config: &Config) -> Result<Option<f64>, ()> {
    let percent = match (
        &config.credit_usage_percent,
        &config.monthly_limit,
        &config.usage,
    ) {
        (Some(p), _, _) => *p,
        (None, Some(limit), Some(used)) => {
            if !limit.val.is_finite() || limit.val <= 0.0 {
                // Limite zero já foi lido como "esgotado" sem estar.
                return Ok(None);
            }
            used.total_used.val / limit.val * 100.0
        }
        _ => return Ok(None),
    };
    if !percent.is_finite() || percent < 0.0 {
        return Err(());
    }
    // Acima de 100 aparece como 100, como nos outros provedores.
    Ok(Some(percent.min(100.0)))
}

/// Nome da janela: pelo tipo do período e, sem ele, pela duração.
fn label(kind: Option<&str>, start: Option<i64>, end: Option<i64>) -> String {
    match kind.map(str::to_ascii_uppercase).as_deref() {
        Some(k) if k.contains("WEEKLY") => return "Semana".into(),
        Some(k) if k.contains("MONTHLY") => return "Mês".into(),
        Some(k) if k.contains("DAILY") => return "Janela de 1 dia".into(),
        _ => {}
    }
    let minutes = match (start, end) {
        (Some(s), Some(e)) if e > s => Some((e - s) / 60_000),
        _ => None,
    };
    // A duração arredondada para horas inteiras cobre períodos como 30 dias
    // que terminam alguns milissegundos antes da hora cheia.
    window_label(minutes.map(|m| (m + 30) / 60 * 60))
}

/// Plano em texto curto, sem nada da conta.
fn plan(tier: Option<&str>) -> Option<String> {
    let tier = tier?.trim();
    let lower = tier.to_ascii_lowercase();
    if lower.contains("supergrok") {
        return Some(if lower.contains("heavy") {
            "Plano SuperGrok Heavy".into()
        } else {
            "Plano SuperGrok".into()
        });
    }
    plan_label(tier)
}

/// Interpreta o `result` de `_x.ai/billing`. `Failed` quando o formato mudou
/// ou o percentual não faz sentido: nunca vira 0% (FR-005).
pub fn parse_billing(result: &Value, fetched_at: i64) -> Outcome {
    let Ok(parsed) = BillingResult::deserialize(result) else {
        return Outcome::Failed;
    };
    let config = &parsed.config;
    let percent = match used_percent(config) {
        Ok(Some(p)) => p,
        Ok(None) => return Outcome::NothingMeasured,
        Err(()) => return Outcome::Failed,
    };
    let period = config.current_period.as_ref();
    let start = period
        .and_then(|p| p.start.as_deref())
        .or(config.billing_period_start.as_deref())
        .and_then(parse_instant);
    let end = period
        .and_then(|p| p.end.as_deref())
        .or(config.billing_period_end.as_deref())
        .and_then(parse_instant);
    let window = UsageWindow {
        id: "period".into(),
        label: label(period.and_then(|p| p.kind.as_deref()), start, end),
        percent,
        resets_at: end.filter(|&e| e > 0),
        expired: false,
    };
    Outcome::Read(Reading {
        fetched_at,
        plan: plan(parsed.subscription_tier.as_deref()),
        windows: vec![window],
    })
}

/// Erro JSON-RPC de `_x.ai/billing` → resultado. Só a classe do erro sai
/// daqui; a mensagem do CLI é descartada. Hipótese (research.md R4): o
/// formato real dos erros ainda não foi visto. Na dúvida, `Failed`.
pub fn classify_error(code: Option<i64>, message: &str) -> Outcome {
    let m = message.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| m.contains(w));
    // Limite primeiro: "rate limit for authenticated user" é espera, não login.
    if has(&["429", "too many requests", "rate limit"]) {
        return Outcome::RateLimited(None);
    }
    // Login que existia e venceu: o "!" fica até entrar de novo (spec 011).
    if has(&[
        "401",
        "unauthorized",
        "token expired",
        "session expired",
        "login again",
        "sign in again",
    ]) {
        return Outcome::AuthFailed;
    }
    // Nunca entrou: no protocolo do CLI, -32000 é "autenticação necessária".
    if code == Some(-32000)
        || has(&[
            "authentication required",
            "not authenticated",
            "not logged in",
            "grok login",
        ])
    {
        return Outcome::SignedOut;
    }
    Outcome::Failed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grok::fixtures::{fixture_lines, response};

    const NOW: i64 = 1_767_000_000_000;

    fn billing(name: &str) -> Value {
        response(&fixture_lines(name), 2)["result"].clone()
    }

    fn read(name: &str) -> Reading {
        match parse_billing(&billing(name), NOW) {
            Outcome::Read(r) => r,
            other => panic!("{name}: esperava leitura, veio {other:?}"),
        }
    }

    #[test]
    fn weekly_quota_with_reset_and_plan() {
        let r = read("billing-ok.jsonl");
        assert_eq!(r.plan.as_deref(), Some("Plano SuperGrok"));
        assert_eq!(r.windows.len(), 1);
        let w = &r.windows[0];
        assert_eq!(w.label, "Semana");
        assert_eq!(w.percent, 40.0);
        assert_eq!(w.resets_at, parse_instant("2026-12-31T15:00:00Z"));
        assert_eq!(r.ring_window().unwrap().percent, 40.0);
    }

    #[test]
    fn the_shape_seen_on_windows_is_read() {
        // Mesmo formato da sonda do Rodrigo, com valores trocados.
        let result = serde_json::json!({
            "config": {
                "creditUsagePercent": 28.0,
                "currentPeriod": {
                    "type": "USAGE_PERIOD_TYPE_WEEKLY",
                    "start": "2026-12-25T20:42:23.553+00:00",
                    "end": "2027-01-01T20:42:23.553+00:00"
                },
                "prepaidBalance": {"val": 0},
                "isUnifiedBillingUser": "x",
                "billingPeriodStart": "2026-12-25T20:42:23.553+00:00",
                "billingPeriodEnd": "2027-01-01T20:42:23.553+00:00"
            },
            "subscription_tier": "SuperGrok"
        });
        let Outcome::Read(r) = parse_billing(&result, NOW) else {
            panic!("esperava leitura");
        };
        assert_eq!(r.windows[0].percent, 28.0);
        assert_eq!(r.windows[0].label, "Semana");
        assert_eq!(
            r.windows[0].resets_at,
            parse_instant("2027-01-01T20:42:23.553Z")
        );
    }

    #[test]
    fn heavy_without_percent_is_nothing_measured_never_zero() {
        assert_eq!(
            parse_billing(&billing("billing-heavy-sem-percentual.jsonl"), NOW),
            Outcome::NothingMeasured
        );
        assert_eq!(
            parse_billing(&billing("billing-limite-zero.jsonl"), NOW),
            Outcome::NothingMeasured
        );
    }

    #[test]
    fn old_shape_uses_used_over_limit() {
        let r = read("billing-formato-antigo.jsonl");
        assert_eq!(r.windows[0].percent, 25.0);
        assert_eq!(r.windows[0].label, "Mês");
        assert_eq!(r.plan.as_deref(), Some("Plano SuperGrok"));
    }

    #[test]
    fn above_one_hundred_shows_one_hundred_and_negative_fails() {
        assert_eq!(read("billing-acima-de-100.jsonl").windows[0].percent, 100.0);
        assert_eq!(
            parse_billing(&billing("billing-percentual-negativo.jsonl"), NOW),
            Outcome::Failed
        );
    }

    #[test]
    fn changed_shape_fails_and_unknown_fields_are_ignored() {
        assert_eq!(
            parse_billing(&billing("billing-sem-config.jsonl"), NOW),
            Outcome::Failed
        );
        let r = read("billing-campo-desconhecido.jsonl");
        assert_eq!(r.windows[0].percent, 12.5);
        // Nada da conta passa para a leitura.
        let text = format!("{r:?}");
        assert!(!text.contains("exemplo.invalid") && !text.contains("equipe"));
    }

    #[test]
    fn plan_names() {
        assert_eq!(plan(Some("SuperGrok")).as_deref(), Some("Plano SuperGrok"));
        assert_eq!(
            plan(Some("SuperGrok Heavy")).as_deref(),
            Some("Plano SuperGrok Heavy")
        );
        assert_eq!(plan(None), None);
        assert_eq!(plan(Some("")), None);
    }

    #[test]
    fn labels_by_type_or_duration() {
        let day = 86_400_000;
        assert_eq!(
            label(Some("USAGE_PERIOD_TYPE_WEEKLY"), None, None),
            "Semana"
        );
        assert_eq!(label(None, Some(0), Some(7 * day)), "Semana");
        assert_eq!(label(None, Some(0), Some(30 * day - 5)), "Mês");
        assert_eq!(label(None, None, None), "Limite");
    }

    #[test]
    fn errors_are_classified_without_keeping_the_message() {
        let class = |name: &str| {
            let r = response(&fixture_lines(name), 2);
            classify_error(
                r["error"]["code"].as_i64(),
                r["error"]["message"].as_str().unwrap_or_default(),
            )
        };
        assert_eq!(class("nao-logado.jsonl"), Outcome::SignedOut);
        assert_eq!(class("login-vencido.jsonl"), Outcome::AuthFailed);
        assert_eq!(class("erro-limite.jsonl"), Outcome::RateLimited(None));
        assert_eq!(class("metodo-inexistente.jsonl"), Outcome::Failed);
        assert_eq!(class("erro-generico.jsonl"), Outcome::Failed);
        // Palavras soltas não bastam (revisão de QA, R1).
        assert_eq!(
            classify_error(Some(-32603), "credits expired"),
            Outcome::Failed
        );
        assert_eq!(
            classify_error(None, "rate limit for authenticated user"),
            Outcome::RateLimited(None)
        );
    }
}
