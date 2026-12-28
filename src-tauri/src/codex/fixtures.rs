//! Fixtures sintéticas do Codex para os testes (`tests/fixtures/codex/`).

use std::path::PathBuf;

use serde_json::Value;

pub fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join("codex")
        .join(name)
}

pub fn fixture_lines(name: &str) -> Vec<String> {
    std::fs::read_to_string(fixture_path(name))
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

/// Resposta (não notificação nem pedido do servidor) com este `id`.
pub fn response(lines: &[String], id: u64) -> Value {
    lines
        .iter()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v.get("method").is_none() && v["id"].as_u64() == Some(id))
        .unwrap_or_else(|| panic!("fixture sem resposta {id}"))
}
