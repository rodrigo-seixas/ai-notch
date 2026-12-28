//! Provedor Codex (spec 005): consumo lido pelo `codex app-server` oficial.
//!
//! O AI Notch não lê nem grava o login do Codex: quem usa e renova o login é
//! o próprio Codex CLI. Módulos: `locate` (onde está o CLI), `rpc` (processo
//! escondido e conversa JSON-RPC) e `response` (único lugar que conhece o
//! formato). Aqui só se junta tudo num `Outcome`.

pub mod locate;
pub mod response;
pub mod rpc;

#[cfg(test)]
pub mod fixtures;

use std::ffi::OsString;
use std::time::Duration;

use crate::provider::Outcome;
use rpc::{FailReason, Launch, RpcOutcome};

pub const PROVIDER_ID: &str = "codex";
/// Tempo limite de uma leitura (FR-005).
pub const TIMEOUT: Duration = Duration::from_secs(20);

/// Uma tentativa: procura o CLI e, se achar, pergunta os limites.
/// O texto devolvido vai para o log: só um motivo curto e fixo.
pub async fn attempt(version: &str) -> (Outcome, String) {
    let path = locate::current_path();
    let Some(mut launch) = locate::find_in(&path, cfg!(windows)) else {
        return (Outcome::NotInstalled, "motivo=-".into());
    };
    // O PATH novo vai junto: o `codex.cmd` precisa achar o Node.js mesmo se
    // ele foi instalado depois de o app abrir.
    launch.env.push((OsString::from("PATH"), path));
    attempt_with(&launch, version, TIMEOUT).await
}

pub async fn attempt_with(launch: &Launch, version: &str, timeout: Duration) -> (Outcome, String) {
    let rpc = rpc::read_limits(launch, version, timeout).await;
    from_rpc(rpc, crate::claude::client::now_ms())
}

/// Resultado do processo → resultado da máquina (research.md R4).
pub fn from_rpc(rpc: RpcOutcome, now: i64) -> (Outcome, String) {
    let (outcome, reason) = match rpc {
        RpcOutcome::Limits(result) => {
            let outcome = response::parse_limits(&result, now);
            let reason = if outcome == Outcome::Failed {
                "formato"
            } else {
                "-"
            };
            (outcome, reason)
        }
        RpcOutcome::Rejected(outcome) => (outcome, "rpc"),
        RpcOutcome::Failed(reason) => (
            Outcome::Failed,
            match reason {
                FailReason::Spawn => "abrir",
                FailReason::Timeout => "tempo",
                FailReason::Exited => "saiu",
                FailReason::Unreadable => "ilegivel",
            },
        ),
    };
    (outcome, format!("motivo={reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Outcome;
    use rpc::tests::{fake, fixture};

    const LONG: Duration = Duration::from_secs(20);

    #[tokio::test]
    async fn every_fixture_reaches_the_expected_outcome() {
        type Check = fn(&Outcome) -> bool;
        let cases: [(&str, Check); 10] = [
            ("limites-pago.jsonl", |o| matches!(o, Outcome::Read(_))),
            ("limites-free.jsonl", |o| matches!(o, Outcome::Read(_))),
            ("sem-janelas.jsonl", |o| *o == Outcome::NothingMeasured),
            ("acima-de-100.jsonl", |o| matches!(o, Outcome::Read(_))),
            ("nao-logado.jsonl", |o| *o == Outcome::AuthFailed),
            ("login-vencido.jsonl", |o| *o == Outcome::AuthFailed),
            ("erro-429.jsonl", |o| *o == Outcome::RateLimited(None)),
            ("erro-rede.jsonl", |o| *o == Outcome::Failed),
            ("codex-antigo.jsonl", |o| *o == Outcome::Failed),
            ("conta-sentinela.jsonl", |o| *o == Outcome::Failed),
        ];
        for (name, expected) in cases {
            let (outcome, _) = attempt_with(&fixture(name), "1.0.0", LONG).await;
            assert!(expected(&outcome), "{name}: {outcome:?}");
        }
    }

    #[tokio::test]
    async fn process_failures_have_short_fixed_reasons() {
        let (outcome, line) = attempt_with(&fake("exit", None), "1.0.0", LONG).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=saiu"));
        let (outcome, line) =
            attempt_with(&fake("silent", None), "1.0.0", Duration::from_secs(2)).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=tempo"));
    }

    #[test]
    fn app_code_never_mentions_the_login_file_or_internal_endpoint() {
        // FR-002: montado por partes para este teste não se acusar.
        let forbidden = [
            ["auth", ".json"].concat(),
            ["wh", "am/"].concat(),
            ["Cred", "Read"].concat(),
            ["CODEX", "_HOME"].concat(),
        ];
        fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    files(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let mut all = Vec::new();
        files(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut all,
        );
        // A pasta de login do Codex, escrita como texto.
        let forbidden = [forbidden.to_vec(), vec![["\".", "codex"].concat()]].concat();
        for path in all {
            let text = std::fs::read_to_string(&path).unwrap();
            for word in &forbidden {
                assert!(
                    !text.contains(word.as_str()),
                    "{} menciona {word}",
                    path.display()
                );
            }
        }
    }
}
