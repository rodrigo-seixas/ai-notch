//! Como o `agy usage --json` é rodado (spec 019): um processo escondido, sem
//! entrada, encerrado no tempo limite (`cli_rpc::run_to_end`). Aqui ficam os
//! testes com um `agy` falso: o próprio executável de teste, como no Copilot.

#[cfg(test)]
pub mod tests {
    use std::ffi::OsString;
    use std::io::Write;
    use std::time::Duration;

    use crate::cli_rpc::{FailReason, Launch, run_to_end};
    use crate::gemini::fixtures::fixture_path;

    const FAKE_MODE: &str = "AI_NOTCH_FAKE_AGY";

    /// Entrada do `agy` falso. Sem a variável, não faz nada.
    #[test]
    fn fake_agy_entry() {
        let Ok(mode) = std::env::var(FAKE_MODE) else {
            return;
        };
        if let Some(path) = mode.strip_prefix("out:") {
            std::io::stdout()
                .write_all(&std::fs::read(path).unwrap())
                .unwrap();
            std::process::exit(0);
        }
        if let Some(path) = mode.strip_prefix("err:") {
            std::io::stderr()
                .write_all(&std::fs::read(path).unwrap())
                .unwrap();
            std::process::exit(1);
        }
        if mode == "silent" {
            std::thread::sleep(Duration::from_secs(3600));
        }
        if mode == "neto-dorme" {
            std::thread::sleep(Duration::from_secs(8));
            std::process::exit(0);
        }
        // Responde e sai, mas deixa um processo filho com a saída aberta.
        if let Some(path) = mode.strip_prefix("neto:") {
            let mut me = std::process::Command::new(std::env::current_exe().unwrap());
            me.args(std::env::args_os().skip(1))
                .env(FAKE_MODE, "neto-dorme")
                .stdin(std::process::Stdio::null());
            me.spawn().unwrap();
            std::io::stdout()
                .write_all(&std::fs::read(path).unwrap())
                .unwrap();
            std::process::exit(0);
        }
        if mode == "huge" {
            let chunk = vec![b'x'; 64 * 1024];
            let mut out = std::io::stdout();
            for _ in 0..40 {
                if out.write_all(&chunk).is_err() {
                    break;
                }
            }
            std::process::exit(0);
        }
    }

    pub(crate) fn fake(mode: &str) -> Launch {
        Launch {
            program: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "gemini::run::tests::fake_agy_entry",
                "--nocapture",
                "--test-threads=1",
                "--quiet",
            ]
            .iter()
            .map(OsString::from)
            .collect(),
            env: vec![(OsString::from(FAKE_MODE), OsString::from(mode))],
        }
    }

    /// `.json` e `saida-invalida.txt` saem na saída normal; `erro-*.txt`, na
    /// de erro, com código 1, como o CLI faz.
    pub(crate) fn fixture(name: &str) -> Launch {
        let stream = if name.starts_with("erro-") {
            "err"
        } else {
            "out"
        };
        fake(&format!("{stream}:{}", fixture_path(name).display()))
    }

    #[tokio::test]
    async fn reads_both_outputs_and_the_exit_code() {
        let done = run_to_end(&fixture("erro-nao-logado.txt"), Duration::from_secs(20))
            .await
            .unwrap();
        assert!(!done.success);
        assert!(done.stderr.contains("sign in"));
        let done = run_to_end(&fixture("usage-free.json"), Duration::from_secs(20))
            .await
            .unwrap();
        assert!(done.success);
        assert!(done.stdout.contains("gemini-weekly"));
    }

    /// Revisão de QA: um filho do CLI que segura a saída aberta não faz a
    /// leitura esperar até o tempo limite.
    #[tokio::test]
    async fn a_child_holding_the_output_does_not_hold_the_reading() {
        let path = fixture_path("usage-free.json");
        let started = std::time::Instant::now();
        let done = run_to_end(
            &fake(&format!("neto:{}", path.display())),
            Duration::from_secs(20),
        )
        .await
        .unwrap();
        assert!(done.stdout.contains("gemini-weekly"));
        assert!(
            started.elapsed() < Duration::from_secs(6),
            "{:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn silent_agy_times_out_and_huge_output_is_unreadable() {
        let started = std::time::Instant::now();
        let outcome = run_to_end(&fake("silent"), Duration::from_secs(2)).await;
        assert_eq!(outcome, Err(FailReason::Timeout));
        assert!(started.elapsed() < Duration::from_secs(10));
        let outcome = run_to_end(&fake("huge"), Duration::from_secs(20)).await;
        assert_eq!(outcome, Err(FailReason::Unreadable));
    }
}
