//! ÚNICO lugar que conhece o formato da resposta de consumo do Claude
//! (constituição, restrições: endpoints internos; spec 003, FR-007).
//!
//! Formato: `specs/003-provedor-claude/contracts/claude-usage.md`. Campos
//! desconhecidos são ignorados; janelas sem `utilization` são descartadas.

use serde_json::Value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::provider::{Outcome, Reading, UsageWindow};

/// Nome em português de cada janela conhecida (research.md R9).
fn label(id: &str) -> Option<String> {
    let fixed = match id {
        "five_hour" => "Sessão atual (5 h)",
        "seven_day" => "Semana",
        "seven_day_opus" => "Semana (Opus)",
        "seven_day_sonnet" => "Semana (Sonnet)",
        _ => {
            let rest = id.strip_prefix("seven_day_")?;
            let mut chars = rest.chars();
            let first = chars.next()?;
            let name: String = first.to_uppercase().chain(chars).collect();
            let name = name.replace('_', " ");
            return Some(format!("Semana ({name})"));
        }
    };
    Some(fixed.to_string())
}

fn order(id: &str) -> (u8, &str) {
    match id {
        "five_hour" => (0, id),
        "seven_day" => (1, id),
        _ => (2, id),
    }
}

/// ISO 8601 (RFC 3339) → ms desde 1970.
pub fn parse_instant(text: &str) -> Option<i64> {
    let at = OffsetDateTime::parse(text, &Rfc3339).ok()?;
    i64::try_from(at.unix_timestamp_nanos() / 1_000_000).ok()
}

/// Interpreta o corpo de uma resposta 200.
pub fn parse(body: &[u8], fetched_at: i64, plan: Option<String>) -> Outcome {
    let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(body) else {
        return Outcome::Failed;
    };
    let mut windows: Vec<UsageWindow> = map
        .iter()
        .filter_map(|(id, value)| {
            let label = label(id)?;
            let object = value.as_object()?;
            let percent = object.get("utilization")?.as_f64()?;
            if !percent.is_finite() {
                return None;
            }
            let resets_at = object
                .get("resets_at")
                .and_then(Value::as_str)
                .and_then(parse_instant);
            Some(UsageWindow {
                id: id.clone(),
                label,
                percent: (percent * 10.0).round() / 10.0,
                resets_at,
                expired: false,
            })
        })
        .collect();
    if windows.is_empty() {
        // Janelas conhecidas presentes e todas vazias: o Claude não mediu
        // nada. Sem nenhuma janela reconhecível (campos renomeados, tipo
        // mudou), é mudança de formato: falha, não "sem medição".
        let known: Vec<&Value> = map
            .iter()
            .filter(|(id, _)| *id == "five_hour" || id.starts_with("seven_day"))
            .map(|(_, v)| v)
            .collect();
        return if !known.is_empty() && known.iter().all(|v| v.is_null()) {
            Outcome::NothingMeasured
        } else {
            Outcome::Failed
        };
    }
    windows.sort_by(|a, b| order(&a.id).cmp(&order(&b.id)));
    Outcome::Read(Reading {
        fetched_at,
        plan,
        windows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const NOW: i64 = 1_767_000_000_000;

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../tests/fixtures/claude")
                .join(name),
        )
        .unwrap()
    }

    fn read(name: &str) -> Reading {
        match parse(&fixture(name), NOW, Some("Plano Max".into())) {
            Outcome::Read(r) => r,
            other => panic!("esperava leitura, veio {other:?}"),
        }
    }

    #[test]
    fn ok_response_has_five_hour_and_week() {
        let r = read("usage-ok.json");
        let ids: Vec<_> = r.windows.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["five_hour", "seven_day"]);
        assert_eq!(r.windows[0].label, "Sessão atual (5 h)");
        assert_eq!(r.windows[0].percent, 37.0);
        assert_eq!(
            r.windows[0].resets_at,
            parse_instant("2026-12-27T17:30:00Z")
        );
        assert_eq!(
            r.windows[1].resets_at,
            parse_instant("2026-12-29T09:00:00Z")
        );
        assert_eq!(r.fetched_at, NOW);
        assert_eq!(r.plan.as_deref(), Some("Plano Max"));
    }

    #[test]
    fn model_windows_come_after_in_alphabetical_order() {
        let r = read("usage-com-modelos.json");
        let labels: Vec<_> = r.windows.iter().map(|w| w.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Sessão atual (5 h)",
                "Semana",
                "Semana (Opus)",
                "Semana (Sonnet)"
            ]
        );
        assert_eq!(r.windows[0].percent, 81.5);
        assert!(r.windows[0].resets_at.is_some(), "aceita fração de segundo");
    }

    #[test]
    fn all_null_windows_is_nothing_measured() {
        assert_eq!(
            parse(&fixture("usage-sem-nada.json"), NOW, None),
            Outcome::NothingMeasured
        );
    }

    #[test]
    fn null_reset_and_out_of_range_percent_are_kept_as_reported() {
        let r = read("usage-reset-nulo.json");
        assert_eq!(r.windows[0].percent, 104.0);
        assert_eq!(r.windows[0].resets_at, None);
        assert_eq!(r.windows[1].percent, -2.0);
    }

    #[test]
    fn unknown_fields_are_ignored_and_new_weekly_windows_get_a_name() {
        let r = read("usage-campo-desconhecido.json");
        let labels: Vec<_> = r.windows.iter().map(|w| w.label.as_str()).collect();
        assert_eq!(labels, ["Sessão atual (5 h)", "Semana (Cowork)"]);
    }

    #[test]
    fn changed_format_is_a_failure_not_nothing_measured() {
        assert_eq!(parse(br#"{"algo":1}"#, NOW, None), Outcome::Failed);
        assert_eq!(
            parse(br#"{"five_hour":{"utilization":"37"}}"#, NOW, None),
            Outcome::Failed
        );
        assert_eq!(parse(b"{}", NOW, None), Outcome::Failed);
    }

    #[test]
    fn non_json_body_is_a_failure() {
        assert_eq!(
            parse(&fixture("usage-nao-json.txt"), NOW, None),
            Outcome::Failed
        );
        assert_eq!(parse(b"[1,2]", NOW, None), Outcome::Failed);
    }
}
