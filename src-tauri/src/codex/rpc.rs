//! Conversa com o `codex app-server` (spec 005, research.md R3 e R7).
//!
//! O processo (escondido, encerrado no fim ou no tempo limite, preso num Job
//! Object no Windows) fica em `crate::cli_rpc`. Aqui só a conversa do Codex.
//! Nada que o Codex escreve vai para log.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncBufRead;
use tokio::process::ChildStdin;

use super::response;
pub use crate::cli_rpc::{FailReason, Launch};
use crate::cli_rpc::{send, wait_response, with_process};
use crate::provider::Outcome;

/// Espera pela resposta de `account/read`, para um Codex que não responde
/// não transformar um login pendente em falha por tempo.
const ACCOUNT_WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
pub enum RpcOutcome {
    /// `result` de `account/rateLimits/read`.
    Limits(Value),
    /// Erro JSON-RPC na leitura, já classificado (research.md R4). A
    /// mensagem do Codex e a resposta de `account/read` são descartadas aqui:
    /// nada disso sai deste módulo.
    Rejected(Outcome),
    Failed(FailReason),
}

pub async fn read_limits(launch: &Launch, version: &str, timeout: Duration) -> RpcOutcome {
    with_process(
        launch,
        timeout,
        RpcOutcome::Failed,
        |mut stdin, mut reader| async move { converse(&mut stdin, &mut reader, version).await },
    )
    .await
}

async fn converse<R: AsyncBufRead + Unpin>(
    stdin: &mut ChildStdin,
    reader: &mut R,
    version: &str,
) -> RpcOutcome {
    let initialize = json!({
        "id": 1,
        "method": "initialize",
        "params": {"clientInfo": {"name": "ai_notch", "title": "AI Notch", "version": version}},
    });
    if let Err(reason) = send(stdin, &initialize).await {
        return RpcOutcome::Failed(reason);
    }
    match wait_response(reader, 1).await {
        Ok(r) if r.get("result").is_some() => {}
        Ok(_) => return RpcOutcome::Failed(FailReason::Unreadable),
        Err(reason) => return RpcOutcome::Failed(reason),
    }
    let requests = [
        json!({"method": "initialized"}),
        json!({"id": 2, "method": "account/rateLimits/read", "params": {"excludeResetCreditDetails": true}}),
    ];
    for request in &requests {
        if let Err(reason) = send(stdin, request).await {
            return RpcOutcome::Failed(reason);
        }
    }
    let limits = match wait_response(reader, 2).await {
        Ok(r) => r,
        Err(reason) => return RpcOutcome::Failed(reason),
    };
    if let Some(result) = limits.get("result") {
        return RpcOutcome::Limits(result.clone());
    }
    let message = limits["error"]["message"].as_str().unwrap_or_default();
    // Só depois de um erro JSON-RPC: há conta? Sem pedir renovação.
    let account_read = json!({"id": 3, "method": "account/read", "params": {}});
    let has_account = match send(stdin, &account_read).await {
        Ok(()) => tokio::time::timeout(ACCOUNT_WAIT, wait_response(reader, 3))
            .await
            .ok()
            .and_then(Result::ok)
            .and_then(|r| r.get("result").and_then(response::has_account)),
        Err(_) => None,
    };
    RpcOutcome::Rejected(response::classify_error(message, has_account))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::codex::fixtures::fixture_path;
    use std::ffi::OsString;
    use std::io::{BufRead, Write};
    use std::path::PathBuf;
    use std::process::Stdio;

    const FAKE_MODE: &str = "AI_NOTCH_FAKE_CODEX";
    const FAKE_LOG: &str = "AI_NOTCH_FAKE_CODEX_LOG";
    const ALLOWED: [&str; 4] = [
        "initialize",
        "initialized",
        "account/rateLimits/read",
        "account/read",
    ];

    /// Codex falso: o próprio executável de teste, chamado de novo com
    /// `AI_NOTCH_FAKE_CODEX`. Nunca entra no instalador e nunca abre o Codex
    /// real. Modos: `fixture:<arquivo>`, `silent`, `exit`, `close` e
    /// `child:<arquivo de pid>`.
    #[test]
    fn fake_codex_entry() {
        let Ok(mode) = std::env::var(FAKE_MODE) else {
            return;
        };
        serve(&mode);
        std::process::exit(0);
    }

    fn serve(mode: &str) {
        let log_path = std::env::var_os(FAKE_LOG);
        let mut out = std::io::stdout();
        // O executor de testes deixa "test ... " sem quebra de linha na saída.
        writeln!(out).unwrap();
        if mode == "exit" {
            std::process::exit(1);
        }
        if mode == "silent" {
            // Não lê nem responde nada: só o tempo limite o encerra.
            std::thread::sleep(Duration::from_secs(3600));
        }
        if let Some(pid_file) = mode.strip_prefix("child:") {
            let grandchild = std::process::Command::new(std::env::current_exe().unwrap())
                .args(fake_args())
                .env(FAKE_MODE, "silent")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            std::fs::write(pid_file, grandchild.id().to_string()).unwrap();
            std::mem::forget(grandchild);
        }
        let mut pending: Vec<String> = match mode.strip_prefix("fixture:") {
            Some(path) => std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .map(String::from)
                .collect(),
            None => Vec::new(),
        };
        pending.reverse();
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { return };
            let request: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            if let Some(path) = &log_path {
                let mut log = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .unwrap();
                writeln!(log, "{request}").unwrap();
            }
            let method = request["method"].as_str().unwrap_or_default();
            if !ALLOWED.contains(&method) {
                // Pedido fora da lista de FR-004: o teste falha.
                std::process::exit(3);
            }
            if mode == "close" {
                std::process::exit(0);
            }
            let Some(id) = request["id"].as_u64() else {
                continue;
            };
            // Escreve as linhas da fixture até a resposta deste `id`.
            while let Some(next) = pending.pop() {
                writeln!(out, "{next}").unwrap();
                out.flush().unwrap();
                let v: Value = serde_json::from_str(&next).unwrap_or(Value::Null);
                if v.get("method").is_none() && v["id"].as_u64() == Some(id) {
                    break;
                }
            }
        }
    }

    fn fake_args() -> Vec<OsString> {
        [
            "--exact",
            "codex::rpc::tests::fake_codex_entry",
            "--nocapture",
            "--test-threads=1",
        ]
        .iter()
        .map(OsString::from)
        .collect()
    }

    pub(crate) fn fake(mode: &str, log: Option<&std::path::Path>) -> Launch {
        let mut env = vec![(OsString::from(FAKE_MODE), OsString::from(mode))];
        if let Some(log) = log {
            env.push((OsString::from(FAKE_LOG), log.as_os_str().to_owned()));
        }
        Launch {
            program: std::env::current_exe().unwrap(),
            args: fake_args(),
            env,
        }
    }

    pub(crate) fn fixture(name: &str) -> Launch {
        fake(&format!("fixture:{}", fixture_path(name).display()), None)
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ai-notch-rpc-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const LONG: Duration = Duration::from_secs(20);

    #[tokio::test]
    async fn reads_limits_and_sends_only_allowed_methods() {
        let dir = temp("allowed");
        let log = dir.join("pedidos.jsonl");
        let launch = fake(
            &format!("fixture:{}", fixture_path("limites-pago.jsonl").display()),
            Some(&log),
        );
        let RpcOutcome::Limits(result) = read_limits(&launch, "9.9.9", LONG).await else {
            panic!("esperava limites");
        };
        assert_eq!(result["rateLimits"]["primary"]["usedPercent"], 37);
        let sent: Vec<Value> = std::fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let methods: Vec<&str> = sent.iter().map(|r| r["method"].as_str().unwrap()).collect();
        assert_eq!(
            methods,
            ["initialize", "initialized", "account/rateLimits/read"],
            "account/read só depois de erro"
        );
        let client = &sent[0]["params"]["clientInfo"];
        assert_eq!(client["title"], "AI Notch");
        assert_eq!(client["name"], "ai_notch");
        assert_eq!(client["version"], "9.9.9");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn error_asks_for_the_account_once() {
        let dir = temp("account");
        let log = dir.join("pedidos.jsonl");
        let launch = fake(
            &format!("fixture:{}", fixture_path("nao-logado.jsonl").display()),
            Some(&log),
        );
        assert_eq!(
            read_limits(&launch, "1.0.0", LONG).await,
            RpcOutcome::Rejected(Outcome::AuthFailed)
        );
        let text = std::fs::read_to_string(&log).unwrap();
        assert_eq!(text.matches("account/read\"").count(), 1);
        assert!(
            text.contains("\"params\":{}"),
            "account/read sem pedir renovação"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn notifications_server_requests_and_banners_are_ignored() {
        let RpcOutcome::Limits(result) =
            read_limits(&fixture("notificacoes.jsonl"), "1.0.0", LONG).await
        else {
            panic!("esperava limites");
        };
        assert_eq!(result["rateLimits"]["primary"]["usedPercent"], 51);
    }

    #[tokio::test]
    async fn silent_codex_times_out() {
        let started = std::time::Instant::now();
        let outcome = read_limits(&fake("silent", None), "1.0.0", Duration::from_secs(2)).await;
        assert_eq!(outcome, RpcOutcome::Failed(FailReason::Timeout));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[tokio::test]
    async fn codex_that_exits_or_closes_fails() {
        assert_eq!(
            read_limits(&fake("exit", None), "1.0.0", LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
        assert_eq!(
            read_limits(&fake("close", None), "1.0.0", LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
    }

    #[tokio::test]
    async fn garbage_only_fails_without_hanging() {
        let started = std::time::Instant::now();
        let outcome = read_limits(
            &fixture("saida-invalida.txt"),
            "1.0.0",
            Duration::from_secs(3),
        )
        .await;
        assert!(matches!(outcome, RpcOutcome::Failed(_)), "{outcome:?}");
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[tokio::test]
    async fn missing_program_fails_to_spawn() {
        let launch = Launch {
            program: PathBuf::from("/caminho/que/nao/existe/codex"),
            args: vec!["app-server".into()],
            env: Vec::new(),
        };
        assert_eq!(
            read_limits(&launch, "1.0.0", LONG).await,
            RpcOutcome::Failed(FailReason::Spawn)
        );
    }

    /// FR-005 e FR-006: depois do tempo limite, nem o Codex nem os filhos
    /// dele continuam abertos (Job Object, só no Windows).
    #[cfg(windows)]
    #[tokio::test]
    async fn timeout_kills_the_codex_and_its_children() {
        let dir = temp("child");
        let pid_file = dir.join("neto.pid");
        let launch = fake(&format!("child:{}", pid_file.display()), None);
        let outcome = read_limits(&launch, "1.0.0", Duration::from_secs(3)).await;
        assert_eq!(outcome, RpcOutcome::Failed(FailReason::Timeout));
        let pid = std::fs::read_to_string(&pid_file).unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        let list = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid.trim()), "/NH"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&list.stdout);
        assert!(
            !text.contains(pid.trim()),
            "o filho do Codex continua aberto"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
