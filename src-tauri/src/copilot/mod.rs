//! Provedor Copilot (spec 018): cota lida pelo Copilot CLI oficial.
//!
//! O AI Notch não lê nem envia o login do Copilot nem o do `gh`: quem usa e
//! renova o login é o próprio CLI. Módulos: `locate` (onde está o CLI), `rpc`
//! (conversa JSON-RPC com cabeçalho) e `response` (único lugar que conhece o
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

pub const PROVIDER_ID: &str = "copilot";
/// Tempo limite de uma leitura (FR-002).
pub const TIMEOUT: Duration = Duration::from_secs(20);

/// Uma tentativa: procura o CLI e, se achar, pergunta a cota.
/// O texto devolvido vai para o log: só um motivo curto e fixo.
pub async fn attempt() -> (Outcome, String) {
    let path = crate::codex::locate::current_path();
    let Some(mut launch) = locate::find_in(&path, cfg!(windows)) else {
        return (Outcome::NotInstalled, "motivo=-".into());
    };
    launch.env.push((OsString::from("PATH"), path));
    attempt_with(&launch, TIMEOUT).await
}

pub async fn attempt_with(launch: &Launch, timeout: Duration) -> (Outcome, String) {
    let rpc = rpc::read_quota(launch, timeout).await;
    from_rpc(rpc, crate::claude::client::now_ms())
}

/// Resultado do processo → resultado da máquina.
pub fn from_rpc(rpc: RpcOutcome, now: i64) -> (Outcome, String) {
    let (outcome, reason) = match rpc {
        RpcOutcome::Quota(result) => {
            let outcome = response::parse_quota(&result, now);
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
    use rpc::tests::{fake, fixture};

    const LONG: Duration = Duration::from_secs(20);

    /// SC-002: cada fixture chega ao resultado esperado, de ponta a ponta.
    #[tokio::test]
    async fn every_fixture_reaches_the_expected_outcome() {
        type Check = fn(&Outcome) -> bool;
        let cases: [(&str, Check); 10] = [
            ("quota-free.jsonl", |o| matches!(o, Outcome::Read(_))),
            ("quota-premium.jsonl", |o| matches!(o, Outcome::Read(_))),
            ("quota-ilimitado.jsonl", |o| *o == Outcome::NothingMeasured),
            ("quota-sem-snapshot.jsonl", |o| {
                *o == Outcome::NothingMeasured
            }),
            ("quota-formato-estranho.jsonl", |o| *o == Outcome::Failed),
            ("nao-logado.jsonl", |o| *o == Outcome::SignedOut),
            ("erro-limite.jsonl", |o| *o == Outcome::RateLimited(None)),
            ("metodo-inexistente.jsonl", |o| *o == Outcome::Failed),
            ("erro-generico.jsonl", |o| *o == Outcome::Failed),
            ("notificacoes.jsonl", |o| matches!(o, Outcome::Read(_))),
        ];
        for (name, expected) in cases {
            let (outcome, _) = attempt_with(&fixture(name), LONG).await;
            assert!(expected(&outcome), "{name}: {outcome:?}");
        }
    }

    #[test]
    fn timeout_is_twenty_seconds() {
        assert_eq!(TIMEOUT, Duration::from_secs(20));
    }

    #[tokio::test]
    async fn failures_have_short_fixed_reasons() {
        let (outcome, line) = attempt_with(&fake("exit", None), LONG).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=saiu"));
        let (outcome, line) = attempt_with(&fake("silent", None), Duration::from_secs(2)).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=tempo"));
        let (_, line) = attempt_with(&fixture("quota-formato-estranho.jsonl"), LONG).await;
        assert_eq!(line, "motivo=formato");
        let (_, line) = attempt_with(&fixture("nao-logado.jsonl"), LONG).await;
        assert_eq!(line, "motivo=rpc");
    }

    #[test]
    fn app_code_never_mentions_the_copilot_or_gh_login() {
        // FR-001: montado por partes para este teste não se acusar.
        let forbidden = [
            ["hosts", ".yml"].concat(),
            ["apps", ".json"].concat(),
            ["copilot", "_internal"].concat(),
            ["auth", " token"].concat(),
            ["GITHUB", "_TOKEN"].concat(),
            ["COPILOT_GITHUB", "_TOKEN"].concat(),
            ["github-", "copilot"].concat(),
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
