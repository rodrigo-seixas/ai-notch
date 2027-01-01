//! Único lugar que conhece o formato da cota do Copilot (spec 018).
//!
//! Contrato: `specs/018-provedor-copilot/contracts/copilot-account-quota.md`.
//! Formato conferido com o Copilot CLI 1.0.98 no Windows do Rodrigo (plano
//! Free, 01/01/2027). Campos desconhecidos são ignorados; dados da conta
//! nunca são lidos (os tipos abaixo nem têm esses campos).

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Value;

use crate::claude::response::parse_instant;
use crate::provider::{Outcome, Reading, UsageWindow};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuotaResult {
    quota_snapshots: HashMap<String, Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    #[serde(default)]
    is_unlimited_entitlement: bool,
    #[serde(default)]
    has_quota: Option<bool>,
    #[serde(default)]
    entitlement_requests: Option<f64>,
    #[serde(default)]
    used_requests: Option<f64>,
    #[serde(default)]
    remaining_percentage: Option<f64>,
    #[serde(default)]
    reset_date: Option<String>,
}

/// Cotas na ordem do anel (FR-003): os créditos premium dos planos pagos;
/// sem eles (Free), o chat, com as sugestões de código no anel de fora.
pub const WINDOWS: [(&str, &str); 3] = [
    ("premium_interactions", "Créditos premium"),
    ("chat", "Chat"),
    ("completions", "Sugestões de código"),
];

/// O Free devolve a hora da consulta como reinício: até 1 minuto depois da
/// leitura (ou antes dela) vale como "não informado".
const RESET_SLACK_MS: i64 = 60_000;

enum Percent {
    Value(f64),
    /// Sem cota (ilimitada, sem `hasQuota`, sem número).
    None,
    /// Número que não faz sentido.
    Invalid,
}

fn used_percent(s: &Snapshot) -> Percent {
    if s.is_unlimited_entitlement || s.has_quota == Some(false) {
        return Percent::None;
    }
    if s.entitlement_requests.is_some_and(|e| e < 0.0) {
        // -1 é "ilimitado" no SDK.
        return Percent::None;
    }
    let percent = match (
        s.remaining_percentage,
        s.entitlement_requests,
        s.used_requests,
    ) {
        (Some(remaining), _, _) => 100.0 - remaining,
        (None, Some(total), Some(used)) if total > 0.0 => used / total * 100.0,
        _ => return Percent::None,
    };
    if !percent.is_finite() {
        return Percent::Invalid;
    }
    if percent < -0.5 {
        // Restante acima de 100%: formato que mudou.
        return Percent::Invalid;
    }
    // Acima de 100 aparece como 100, como nos outros provedores.
    Percent::Value(percent.clamp(0.0, 100.0))
}

/// Interpreta o `result` de `account.getQuota`. `Failed` quando o formato
/// mudou ou o percentual não faz sentido: nunca vira 0% (FR-006).
pub fn parse_quota(result: &Value, fetched_at: i64) -> Outcome {
    let Ok(parsed) = QuotaResult::deserialize(result) else {
        return Outcome::Failed;
    };
    let mut windows = Vec::new();
    for (id, label) in WINDOWS {
        let Some(raw) = parsed.quota_snapshots.get(id) else {
            continue;
        };
        let Ok(snapshot) = Snapshot::deserialize(raw) else {
            return Outcome::Failed;
        };
        let percent = match used_percent(&snapshot) {
            Percent::Value(p) => p,
            Percent::None => continue,
            Percent::Invalid => return Outcome::Failed,
        };
        let resets_at = snapshot
            .reset_date
            .as_deref()
            .and_then(parse_instant)
            .filter(|&r| r > fetched_at + RESET_SLACK_MS);
        windows.push(UsageWindow {
            id: id.into(),
            label: label.into(),
            percent,
            resets_at,
            expired: false,
        });
    }
    if windows.is_empty() {
        return Outcome::NothingMeasured;
    }
    // Com créditos premium, o chat e as sugestões (ilimitados nos planos
    // pagos) não disputam o anel; se vierem com cota, ficam no card.
    Outcome::Read(Reading {
        fetched_at,
        plan: None,
        windows,
    })
}

/// Erro JSON-RPC de `account.getQuota` → resultado. Só a classe do erro sai
/// daqui; a mensagem do CLI é descartada. Visto no 1.0.98: sem login, -32603
/// "Not authenticated. Please authenticate first.". Na dúvida, `Failed`.
pub fn classify_error(_code: Option<i64>, message: &str) -> Outcome {
    let m = message.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| m.contains(w));
    if has(&["429", "too many requests", "rate limit"]) {
        return Outcome::RateLimited(None);
    }
    // Login que existia e venceu: o "!" fica até entrar de novo (spec 011).
    if has(&[
        "401",
        "unauthorized",
        "token expired",
        "bad credentials",
        "login again",
        "sign in again",
    ]) {
        return Outcome::AuthFailed;
    }
    if has(&[
        "not authenticated",
        "authenticate first",
        "not logged in",
        "authentication required",
    ]) {
        return Outcome::SignedOut;
    }
    Outcome::Failed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::copilot::fixtures::{fixture_lines, response};

    /// 2027-01-01T18:05:13Z, a hora da sonda do Rodrigo.
    const NOW: i64 = 1_798_826_713_000;

    fn quota(name: &str) -> Value {
        response(&fixture_lines(name), 1)["result"].clone()
    }

    fn read(name: &str) -> Reading {
        match parse_quota(&quota(name), NOW) {
            Outcome::Read(r) => r,
            other => panic!("{name}: {other:?}"),
        }
    }

    #[test]
    fn free_plan_reads_chat_then_completions_without_a_reset() {
        let r = read("quota-free.jsonl");
        let ids: Vec<&str> = r.windows.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["chat", "completions"]);
        assert_eq!(r.windows[0].label, "Chat");
        assert_eq!(r.windows[0].percent, 30.0);
        assert_eq!(r.windows[1].percent, 10.0);
        // O reinício veio igual à hora da leitura: não informado.
        assert!(r.windows.iter().all(|w| w.resets_at.is_none()));
        assert_eq!(r.ring_window().unwrap().id, "chat");
        assert_eq!(r.outer_window().unwrap().id, "completions");
        assert_eq!(r.plan, None);
    }

    #[test]
    fn paid_plan_reads_premium_credits_with_the_reset() {
        let r = read("quota-premium.jsonl");
        assert_eq!(r.windows[0].id, "premium_interactions");
        assert_eq!(r.windows[0].label, "Créditos premium");
        assert_eq!(r.windows[0].percent, 42.5);
        assert_eq!(
            r.windows[0].resets_at,
            parse_instant("2027-02-01T00:00:00.000Z")
        );
        assert_eq!(r.windows.len(), 1, "chat e sugestões ilimitados ficam fora");
        assert_eq!(r.ring_window().unwrap().id, "premium_interactions");
        assert!(r.outer_window().is_none());
    }

    #[test]
    fn unlimited_or_empty_is_nothing_measured_never_zero() {
        for name in ["quota-ilimitado.jsonl", "quota-sem-snapshot.jsonl"] {
            assert_eq!(
                parse_quota(&quota(name), NOW),
                Outcome::NothingMeasured,
                "{name}"
            );
        }
    }

    #[test]
    fn strange_numbers_and_shapes_fail() {
        assert_eq!(
            parse_quota(&quota("quota-formato-estranho.jsonl"), NOW),
            Outcome::Failed
        );
        assert_eq!(parse_quota(&serde_json::json!({}), NOW), Outcome::Failed);
        let over = serde_json::json!({"quotaSnapshots": {"chat": {
            "hasQuota": true, "entitlementRequests": 200, "remainingPercentage": 180}}});
        assert_eq!(parse_quota(&over, NOW), Outcome::Failed);
        let used = serde_json::json!({"quotaSnapshots": {"chat": {
            "hasQuota": true, "entitlementRequests": 200, "usedRequests": 250}}});
        let Outcome::Read(r) = parse_quota(&used, NOW) else {
            panic!()
        };
        assert_eq!(r.windows[0].percent, 100.0);
    }

    #[test]
    fn errors_are_classified_by_class_only() {
        let signed_out = "Request account.getQuota failed with message: Not authenticated. Please authenticate first.";
        assert_eq!(classify_error(Some(-32603), signed_out), Outcome::SignedOut);
        assert_eq!(
            classify_error(Some(-32603), "HTTP 429 rate limit exceeded"),
            Outcome::RateLimited(None)
        );
        assert_eq!(
            classify_error(Some(-32603), "401 Bad credentials"),
            Outcome::AuthFailed
        );
        assert_eq!(
            classify_error(Some(-32601), "Method not found"),
            Outcome::Failed
        );
        assert_eq!(classify_error(None, ""), Outcome::Failed);
    }
}
