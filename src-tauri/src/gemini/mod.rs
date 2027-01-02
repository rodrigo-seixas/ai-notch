//! Provedor Gemini (spec 019): cota lida pelo Antigravity CLI oficial (`agy`).
//!
//! O AI Notch não lê nem envia o login do Google: quem usa e renova o login é
//! o próprio `agy`. Módulos: `locate` (onde está o CLI), `run` (roda
//! `agy usage --json`) e `response` (único lugar que conhece o formato).

pub mod locate;
pub mod response;
pub mod run;

#[cfg(test)]
pub mod fixtures;

use std::ffi::OsString;
use std::time::Duration;

use crate::cli_rpc::{FailReason, Finished, Launch};
use crate::provider::Outcome;

pub const PROVIDER_ID: &str = "gemini";
/// Tempo limite de uma leitura (FR-002).
pub const TIMEOUT: Duration = Duration::from_secs(20);

/// Uma tentativa: procura o CLI e, se achar, pergunta a cota.
/// O texto devolvido vai para o log: só um motivo curto e fixo (FR-006).
pub async fn attempt() -> (Outcome, String) {
    let path = crate::codex::locate::current_path();
    let extra = locate::install_dirs(std::env::var_os("LOCALAPPDATA").as_deref());
    let Some(mut launch) = locate::find_in(&path, &extra, cfg!(windows)) else {
        return (Outcome::NotInstalled, "motivo=-".into());
    };
    launch.env.push((OsString::from("PATH"), path));
    attempt_with(&launch, TIMEOUT).await
}

pub async fn attempt_with(launch: &Launch, timeout: Duration) -> (Outcome, String) {
    let run = crate::cli_rpc::run_to_end(launch, timeout).await;
    from_run(run, crate::claude::client::now_ms())
}

/// Resultado do processo → resultado da máquina. Nada do que o CLI escreveu
/// vai para o texto do log.
pub fn from_run(run: Result<Finished, FailReason>, now: i64) -> (Outcome, String) {
    let reason = match run {
        Ok(done) => {
            // Um JSON na saída vale mesmo com código de saída diferente de 0.
            if let Some(outcome) = response::parse_usage(&done.stdout, now) {
                let reason = if outcome == Outcome::Failed {
                    "formato"
                } else {
                    "-"
                };
                return (outcome, format!("motivo={reason}"));
            }
            // A mensagem de erro vem na saída de erro; sem ela, na normal.
            let text = if done.stderr.trim().is_empty() {
                &done.stdout
            } else {
                &done.stderr
            };
            let (outcome, reason) = response::classify_error(text);
            return (outcome, format!("motivo={reason}"));
        }
        Err(FailReason::Spawn) => "abrir",
        Err(FailReason::Timeout) => "tempo",
        Err(FailReason::Exited) => "saiu",
        Err(FailReason::Unreadable) => "ilegivel",
    };
    (Outcome::Failed, format!("motivo={reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use run::tests::{fake, fixture};

    const LONG: Duration = Duration::from_secs(20);

    /// SC-002: cada fixture chega ao resultado esperado, de ponta a ponta.
    #[tokio::test]
    async fn every_fixture_reaches_the_expected_outcome() {
        type Check = fn(&Outcome) -> bool;
        let cases: [(&str, Check, &str); 14] = [
            ("usage-free.json", |o| matches!(o, Outcome::Read(_)), "-"),
            ("usage-pro.json", |o| matches!(o, Outcome::Read(_)), "-"),
            ("usage-raiz.json", |o| matches!(o, Outcome::Read(_)), "-"),
            (
                "usage-nao-usado.json",
                |o| matches!(o, Outcome::Read(_)),
                "-",
            ),
            (
                "usage-so-terceiros.json",
                |o| *o == Outcome::NothingMeasured,
                "-",
            ),
            (
                "usage-fracao-invalida.json",
                |o| *o == Outcome::Failed,
                "formato",
            ),
            (
                "usage-formato-estranho.json",
                |o| *o == Outcome::Failed,
                "formato",
            ),
            (
                "usage-conta-sentinela.json",
                |o| matches!(o, Outcome::Read(_)),
                "-",
            ),
            ("erro-nao-logado.txt", |o| *o == Outcome::SignedOut, "login"),
            (
                "erro-login-vencido.txt",
                |o| *o == Outcome::AuthFailed,
                "login-vencido",
            ),
            (
                "erro-limite.txt",
                |o| *o == Outcome::RateLimited(None),
                "limite",
            ),
            (
                "erro-cli-antigo.txt",
                |o| *o == Outcome::Failed,
                "cli-antigo",
            ),
            ("erro-generico.txt", |o| *o == Outcome::Failed, "saida"),
            ("saida-invalida.txt", |o| *o == Outcome::Failed, "saida"),
        ];
        for (name, expected, reason) in cases {
            let (outcome, line) = attempt_with(&fixture(name), LONG).await;
            assert!(expected(&outcome), "{name}: {outcome:?}");
            assert_eq!(line, format!("motivo={reason}"), "{name}");
        }
    }

    #[test]
    fn timeout_is_twenty_seconds() {
        assert_eq!(TIMEOUT, Duration::from_secs(20));
    }

    #[tokio::test]
    async fn process_failures_have_short_fixed_reasons() {
        let (outcome, line) = attempt_with(&fake("silent"), Duration::from_secs(2)).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=tempo"));
        let (outcome, line) = attempt_with(&fake("huge"), LONG).await;
        assert_eq!(
            (outcome, line.as_str()),
            (Outcome::Failed, "motivo=ilegivel")
        );
        let missing = Launch {
            program: std::path::PathBuf::from("/nao/existe/agy"),
            args: vec![],
            env: vec![],
        };
        let (outcome, line) = attempt_with(&missing, LONG).await;
        assert_eq!((outcome, line.as_str()), (Outcome::Failed, "motivo=abrir"));
    }

    #[tokio::test]
    async fn account_data_never_reaches_the_reading_or_the_log() {
        let (outcome, line) = attempt_with(&fixture("usage-conta-sentinela.json"), LONG).await;
        let text = format!("{outcome:?} {line}");
        for word in ["sentinela", "SENTINELA", "example.invalid", "Conta"] {
            assert!(!text.contains(word), "{word} em {text}");
        }
    }

    #[test]
    fn app_code_never_mentions_the_google_login() {
        // FR-001: montado por partes para este teste não se acusar.
        let forbidden = [
            ["oauth", "_creds"].concat(),
            ["\".", "gemini"].concat(),
            [".gem", "ini/"].concat(),
            ["\".", "antigravity"].concat(),
            ["Cred", "Read"].concat(),
            ["cloud", "code-pa"].concat(),
            ["retrieve", "UserQuota"].concat(),
            ["load", "CodeAssist"].concat(),
        ];
        fn files(dir: &std::path::Path, exts: &[&str], out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    files(&path, exts, out);
                } else if path
                    .extension()
                    .is_some_and(|e| exts.iter().any(|x| e == *x))
                {
                    out.push(path);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut all = Vec::new();
        files(&root.join("src"), &["rs"], &mut all);
        files(&root.join("..").join("src"), &["ts", "tsx"], &mut all);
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
