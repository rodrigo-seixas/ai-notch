//! Único lugar que conhece o formato do `agy usage --json` (spec 019).
//!
//! Contrato: `specs/019-provedor-gemini/contracts/agy-usage.md`. Formato
//! conferido com o Antigravity CLI 1.6.7 no Windows do Rodrigo (plano Free,
//! 02/01/2027). Só os campos dos baldes são lidos; nada da conta.

use serde::Deserialize;
use serde_json::Value;

use crate::claude::response::parse_instant;
use crate::provider::{Outcome, Reading, UsageWindow};

#[derive(Deserialize)]
struct Bucket {
    #[serde(default)]
    id: String,
    #[serde(default)]
    window: Option<String>,
    remaining_fraction: Option<f64>,
    #[serde(default)]
    reset_time: Option<String>,
}

/// Janelas na ordem do anel (FR-003): as 5 horas dos planos pagos, com a
/// semana no anel de fora; sem elas (Free), a semana. Os ids são os do Claude
/// para valer a mesma regra de anel e de anel de fora.
const FIVE_HOURS: (&str, &str) = ("five_hour", "5 h");
const WEEK: (&str, &str) = ("seven_day", "Semana");

/// Reinício antes disso é o "1970" de balde não usado: não informado.
const MIN_RESET_MS: i64 = 365 * 24 * 60 * 60 * 1000;

fn window_of(bucket: &Bucket) -> Option<(&'static str, &'static str)> {
    let window = bucket.window.as_deref().unwrap_or_default();
    if window == "5h" || bucket.id.ends_with("-5h") {
        Some(FIVE_HOURS)
    } else if window == "weekly" || bucket.id.ends_with("-weekly") {
        Some(WEEK)
    } else {
        None
    }
}

/// Interpreta a saída. `None` quando não é um JSON com `groups` (aí a saída é
/// uma mensagem de erro); `Some(Failed)` quando o formato mudou ou a fração
/// não faz sentido: nunca vira 0% (FR-004).
pub fn parse_usage(stdout: &str, fetched_at: i64) -> Option<Outcome> {
    // O JSON começa numa linha própria; um aviso antes dele não atrapalha.
    let start = stdout.match_indices('{').map(|(i, _)| i).find(|&i| {
        stdout[..i]
            .chars()
            .rev()
            .take_while(|c| *c != '\n')
            .all(char::is_whitespace)
    })?;
    let value: Value = serde_json::from_str(stdout[start..].trim()).ok()?;
    // Embrulhado pelo CLI (`command.data`) ou direto na raiz.
    let data = match value.pointer("/command/data") {
        Some(d) if d.is_object() => d,
        _ => &value,
    };
    let Some(groups) = data.get("groups")?.as_array() else {
        return Some(Outcome::Failed);
    };
    let mut windows: Vec<UsageWindow> = Vec::new();
    // Só o Gemini é tipado: um balde estranho de terceiros (`3p-*`) não
    // derruba a leitura.
    let buckets = groups
        .iter()
        .filter_map(|g| g.get("buckets")?.as_array())
        .flatten()
        .filter(|b| {
            b.get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| id.starts_with("gemini-"))
        });
    for raw in buckets {
        let Ok(bucket) = Bucket::deserialize(raw) else {
            return Some(Outcome::Failed);
        };
        let Some((id, label)) = window_of(&bucket) else {
            continue;
        };
        let Some(fraction) = bucket.remaining_fraction else {
            return Some(Outcome::Failed);
        };
        if !fraction.is_finite() || !(-0.005..=1.005).contains(&fraction) {
            return Some(Outcome::Failed);
        }
        if windows.iter().any(|w| w.id == id) {
            continue;
        }
        let resets_at = bucket
            .reset_time
            .as_deref()
            .and_then(parse_instant)
            .filter(|&r| r >= MIN_RESET_MS);
        windows.push(UsageWindow {
            id: id.into(),
            label: label.into(),
            percent: ((1.0 - fraction) * 100.0).clamp(0.0, 100.0),
            resets_at,
            expired: false,
        });
    }
    if windows.is_empty() {
        return Some(Outcome::NothingMeasured);
    }
    windows.sort_by_key(|w| w.id != FIVE_HOURS.0);
    Some(Outcome::Read(Reading {
        fetched_at,
        plan: None,
        windows,
    }))
}

/// Mensagem do CLI (saída de erro ou texto solto) → resultado e motivo curto.
/// O texto em si nunca sai daqui. Códigos HTTP só contam como palavra inteira.
pub fn classify_error(text: &str) -> (Outcome, &'static str) {
    let t = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    let code = |c: &str| {
        t.split(|ch: char| !ch.is_ascii_alphanumeric())
            .any(|w| w == c)
    };
    let sign_in = has(&[
        "sign in",
        "signin",
        "log in",
        "not logged",
        "unauthenticated",
    ]);
    let expired = has(&[
        "session has expired",
        "login expired",
        "token expired",
        "invalid_grant",
        "reauth",
        "sign in again",
        "log in again",
    ]);
    if expired || (!sign_in && (code("401") || has(&["unauthorized"]))) {
        // Já entrou e o login venceu: "!" até entrar de novo.
        (Outcome::AuthFailed, "login-vencido")
    } else if sign_in {
        // Nunca entrou: "!" que some (spec 011).
        (Outcome::SignedOut, "login")
    } else if code("429") || has(&["rate limit", "resource_exhausted", "too many requests"]) {
        (Outcome::RateLimited(None), "limite")
    } else if has(&[
        "unexpected argument",
        "unrecognized subcommand",
        "unknown command",
    ]) {
        (Outcome::Failed, "cli-antigo")
    } else {
        (Outcome::Failed, "saida")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gemini::fixtures::fixture_text;

    const NOW: i64 = 1_767_312_000_000;

    fn read(name: &str) -> Reading {
        match parse_usage(&fixture_text(name), NOW) {
            Some(Outcome::Read(r)) => r,
            other => panic!("{name}: {other:?}"),
        }
    }

    #[test]
    fn free_plan_is_only_the_week() {
        let r = read("usage-free.json");
        assert_eq!(r.windows.len(), 1);
        let w = &r.windows[0];
        assert_eq!((w.id.as_str(), w.label.as_str()), ("seven_day", "Semana"));
        assert!((w.percent - 4.08).abs() < 1e-9, "{}", w.percent);
        assert_eq!(w.resets_at, parse_instant("2027-01-09T00:21:33Z"));
        assert_eq!(r.ring_window().unwrap().id, "seven_day");
        assert!(r.outer_window().is_none(), "Free: sem anel de fora");
        assert_eq!(r.plan, None);
    }

    #[test]
    fn paid_plans_put_five_hours_in_the_ring_and_the_week_outside() {
        let r = read("usage-pro.json");
        let ids: Vec<&str> = r.windows.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["five_hour", "seven_day"], "terceiros fora");
        assert!((r.windows[0].percent - 42.0).abs() < 1e-9);
        assert_eq!(r.ring_window().unwrap().id, "five_hour");
        assert_eq!(r.outer_window().unwrap().id, "seven_day");
    }

    #[test]
    fn groups_at_the_root_also_work() {
        assert_eq!(read("usage-raiz.json").windows[0].percent, 50.0);
    }

    #[test]
    fn unused_bucket_has_no_reset_date() {
        let r = read("usage-nao-usado.json");
        assert_eq!((r.windows[0].percent, r.windows[0].resets_at), (0.0, None));
    }

    #[test]
    fn nothing_from_gemini_is_nothing_measured_never_zero() {
        assert_eq!(
            parse_usage(&fixture_text("usage-so-terceiros.json"), NOW),
            Some(Outcome::NothingMeasured)
        );
    }

    #[test]
    fn strange_formats_fail() {
        for name in ["usage-fracao-invalida.json", "usage-formato-estranho.json"] {
            assert_eq!(
                parse_usage(&fixture_text(name), NOW),
                Some(Outcome::Failed),
                "{name}"
            );
        }
        let no_fraction = r#"{"groups":[{"buckets":[{"id":"gemini-weekly","window":"weekly"}]}]}"#;
        assert_eq!(parse_usage(no_fraction, NOW), Some(Outcome::Failed));
        let negative =
            r#"{"groups":[{"buckets":[{"id":"gemini-weekly","remaining_fraction":-0.3}]}]}"#;
        assert_eq!(parse_usage(negative, NOW), Some(Outcome::Failed));
    }

    #[test]
    fn text_or_json_without_groups_is_not_a_reading() {
        assert_eq!(parse_usage("Error: Please sign in", NOW), None);
        assert_eq!(parse_usage(r#"{"status":"ERROR"}"#, NOW), None);
        assert_eq!(parse_usage("", NOW), None);
        // Aviso numa linha antes do JSON: ainda é leitura.
        let warned = format!(
            "Aviso: versão nova disponível\n{}",
            fixture_text("usage-raiz.json")
        );
        assert!(matches!(parse_usage(&warned, NOW), Some(Outcome::Read(_))));
    }

    #[test]
    fn full_and_empty_fractions_are_the_edges() {
        let full = r#"{"groups":[{"buckets":[{"id":"gemini-weekly","window":"weekly","remaining_fraction":0}]}]}"#;
        let Some(Outcome::Read(r)) = parse_usage(full, NOW) else {
            panic!()
        };
        assert_eq!(r.windows[0].percent, 100.0);
    }

    #[test]
    fn codes_only_count_as_whole_words_and_first_sign_in_is_not_expired() {
        let id = "Error: request 4015-a429b failed (certificate has expired)";
        assert_eq!(classify_error(id), (Outcome::Failed, "saida"));
        let first = "401 Unauthenticated: please sign in";
        assert_eq!(classify_error(first), (Outcome::SignedOut, "login"));
        assert_eq!(
            classify_error("HTTP 401 Unauthorized"),
            (Outcome::AuthFailed, "login-vencido")
        );
        assert_eq!(
            classify_error("status 429"),
            (Outcome::RateLimited(None), "limite")
        );
    }

    #[test]
    fn a_strange_third_party_bucket_does_not_break_the_reading() {
        let text = r#"{"groups":[{"buckets":[{"id":null},{"id":"3p-5h","remaining_fraction":"x"},
            {"id":"gemini-weekly","window":"weekly","remaining_fraction":0.5}]}]}"#;
        assert!(matches!(parse_usage(text, NOW), Some(Outcome::Read(_))));
    }

    #[test]
    fn invalid_reset_time_has_no_date() {
        let text = r#"{"groups":[{"buckets":[{"id":"gemini-weekly","window":"weekly","remaining_fraction":0.5,"reset_time":"amanhã"}]}]}"#;
        let Some(Outcome::Read(r)) = parse_usage(text, NOW) else {
            panic!()
        };
        assert_eq!(r.windows[0].resets_at, None);
    }

    #[test]
    fn errors_are_classified_with_short_reasons() {
        let cases = [
            ("erro-nao-logado.txt", Outcome::SignedOut, "login"),
            (
                "erro-login-vencido.txt",
                Outcome::AuthFailed,
                "login-vencido",
            ),
            ("erro-limite.txt", Outcome::RateLimited(None), "limite"),
            ("erro-cli-antigo.txt", Outcome::Failed, "cli-antigo"),
            ("erro-generico.txt", Outcome::Failed, "saida"),
        ];
        for (name, outcome, reason) in cases {
            assert_eq!(
                classify_error(&fixture_text(name)),
                (outcome, reason),
                "{name}"
            );
        }
    }
}
