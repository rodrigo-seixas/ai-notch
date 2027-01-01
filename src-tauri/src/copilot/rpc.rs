//! Conversa com o `copilot --headless --stdio` (spec 018, contrato em
//! `specs/018-provedor-copilot/contracts/copilot-account-quota.md`).
//!
//! Um pedido só: `account.getQuota`. Nenhuma sessão é aberta e nada é pedido
//! ao modelo, então a leitura não gasta a cota. As mensagens têm cabeçalho
//! `Content-Length` (como o LSP). O processo (escondido, encerrado no fim ou
//! no tempo limite, preso num Job Object no Windows) fica em
//! `crate::cli_rpc`. Nada que o Copilot escreve vai para log.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncBufRead;
use tokio::process::ChildStdin;

use super::response;
pub use crate::cli_rpc::{FailReason, Launch};
use crate::cli_rpc::{send_framed, wait_framed_response, with_process};
use crate::provider::Outcome;

/// Métodos que o AI Notch pede ao Copilot (FR-002). Os testes conferem.
pub const METHODS: [&str; 1] = ["account.getQuota"];

#[derive(Debug, Clone, PartialEq)]
pub enum RpcOutcome {
    /// `result` de `account.getQuota`.
    Quota(Value),
    /// Erro JSON-RPC, já classificado, com o código numérico (vai para o
    /// log: separa um CLI antigo, -32601, de um erro do servidor). A mensagem
    /// do Copilot é descartada aqui: nada dela sai deste módulo.
    Rejected(Outcome, Option<i64>),
    Failed(FailReason),
}

pub async fn read_quota(launch: &Launch, timeout: Duration) -> RpcOutcome {
    with_process(
        launch,
        timeout,
        RpcOutcome::Failed,
        |mut stdin, mut reader| async move { converse(&mut stdin, &mut reader).await },
    )
    .await
}

async fn converse<R: AsyncBufRead + Unpin>(stdin: &mut ChildStdin, reader: &mut R) -> RpcOutcome {
    let quota = json!({"jsonrpc": "2.0", "id": 1, "method": METHODS[0], "params": {}});
    if let Err(reason) = send_framed(stdin, &quota).await {
        return RpcOutcome::Failed(reason);
    }
    match wait_framed_response(reader, 1).await {
        Ok(r) => match r.get("result") {
            Some(result) => RpcOutcome::Quota(result.clone()),
            None => {
                let error = &r["error"];
                let code = error["code"].as_i64();
                RpcOutcome::Rejected(
                    response::classify_error(code, error["message"].as_str().unwrap_or_default()),
                    code,
                )
            }
        },
        Err(reason) => RpcOutcome::Failed(reason),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::copilot::fixtures::fixture_path;
    use std::ffi::OsString;
    use std::io::{BufRead, Write};

    const FAKE_MODE: &str = "AI_NOTCH_FAKE_COPILOT";
    const FAKE_LOG: &str = "AI_NOTCH_FAKE_COPILOT_LOG";

    /// Copilot falso: o próprio executável de teste, chamado de novo com
    /// `AI_NOTCH_FAKE_COPILOT`. Nunca entra no instalador e nunca abre o
    /// Copilot real. Modos: `fixture:<arquivo>`, `silent`, `exit` e `close`.
    /// A fixture tem uma mensagem JSON por linha; o falso põe o cabeçalho.
    #[test]
    fn fake_copilot_entry() {
        let Ok(mode) = std::env::var(FAKE_MODE) else {
            return;
        };
        serve(&mode);
        std::process::exit(0);
    }

    fn write_framed(out: &mut impl Write, body: &str) {
        write!(out, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        out.flush().unwrap();
    }

    /// Lê um pedido com cabeçalho da entrada; `None` quando ela fecha.
    fn read_framed(input: &mut impl BufRead) -> Option<Value> {
        let mut length = 0usize;
        loop {
            let mut line = String::new();
            if input.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(v) = line.strip_prefix("Content-Length:") {
                length = v.trim().parse().ok()?;
            }
        }
        let mut body = vec![0u8; length];
        input.read_exact(&mut body).ok()?;
        serde_json::from_slice(&body).ok()
    }

    fn serve(mode: &str) {
        let log_path = std::env::var_os(FAKE_LOG);
        let mut out = std::io::stdout();
        // O executor de testes deixa "test ... " sem quebra de linha na saída:
        // o leitor ignora o que vem antes do primeiro cabeçalho.
        writeln!(out).unwrap();
        if mode == "exit" {
            std::process::exit(1);
        }
        if mode == "silent" {
            std::thread::sleep(Duration::from_secs(3600));
        }
        if let Some(path) = mode.strip_prefix("raw:") {
            out.write_all(&std::fs::read(path).unwrap()).unwrap();
            out.flush().unwrap();
            std::thread::sleep(Duration::from_secs(3600));
        }
        let mut pending: Vec<String> = match mode.strip_prefix("fixture:") {
            Some(path) => std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(String::from)
                .collect(),
            None => Vec::new(),
        };
        pending.reverse();
        let mut input = std::io::stdin().lock();
        while let Some(request) = read_framed(&mut input) {
            if let Some(path) = &log_path {
                let mut log = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .unwrap();
                writeln!(log, "{request}").unwrap();
            }
            let method = request["method"].as_str().unwrap_or_default();
            if !METHODS.contains(&method) {
                // Pedido fora da lista (por exemplo, abrir sessão): o teste falha.
                std::process::exit(3);
            }
            if mode == "close" {
                std::process::exit(0);
            }
            let Some(id) = request["id"].as_u64() else {
                continue;
            };
            while let Some(next) = pending.pop() {
                write_framed(&mut out, &next);
                let v: Value = serde_json::from_str(&next).unwrap_or(Value::Null);
                if v.get("method").is_none() && v["id"].as_u64() == Some(id) {
                    break;
                }
            }
        }
    }

    pub(crate) fn fake(mode: &str, log: Option<&std::path::Path>) -> Launch {
        let mut env = vec![(OsString::from(FAKE_MODE), OsString::from(mode))];
        if let Some(log) = log {
            env.push((OsString::from(FAKE_LOG), log.as_os_str().to_owned()));
        }
        Launch {
            program: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "copilot::rpc::tests::fake_copilot_entry",
                "--nocapture",
                "--test-threads=1",
            ]
            .iter()
            .map(OsString::from)
            .collect(),
            env,
        }
    }

    pub(crate) fn fixture(name: &str) -> Launch {
        fake(&format!("fixture:{}", fixture_path(name).display()), None)
    }

    const LONG: Duration = Duration::from_secs(20);

    #[tokio::test]
    async fn reads_quota_and_asks_nothing_of_the_model() {
        let dir = std::env::temp_dir().join(format!("ai-notch-copilot-rpc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("pedidos.jsonl");
        let launch = fake(
            &format!("fixture:{}", fixture_path("quota-free.jsonl").display()),
            Some(&log),
        );
        let RpcOutcome::Quota(result) = read_quota(&launch, LONG).await else {
            panic!("esperava a cota");
        };
        assert_eq!(result["quotaSnapshots"]["chat"]["entitlementRequests"], 200);
        let sent: Vec<Value> = std::fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let methods: Vec<&str> = sent.iter().map(|r| r["method"].as_str().unwrap()).collect();
        assert_eq!(methods, METHODS);
        assert_eq!(sent[0]["params"], serde_json::json!({}));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn notifications_and_requests_are_ignored() {
        let RpcOutcome::Quota(result) = read_quota(&fixture("notificacoes.jsonl"), LONG).await
        else {
            panic!("esperava a cota");
        };
        assert_eq!(result["quotaSnapshots"]["chat"]["remainingPercentage"], 40);
    }

    #[tokio::test]
    async fn errors_are_classified() {
        assert_eq!(
            read_quota(&fixture("nao-logado.jsonl"), LONG).await,
            RpcOutcome::Rejected(Outcome::SignedOut, Some(-32603))
        );
        assert_eq!(
            read_quota(&fixture("metodo-inexistente.jsonl"), LONG).await,
            RpcOutcome::Rejected(Outcome::Failed, Some(-32601))
        );
    }

    #[tokio::test]
    async fn silent_copilot_times_out() {
        let started = std::time::Instant::now();
        let outcome = read_quota(&fake("silent", None), Duration::from_secs(2)).await;
        assert_eq!(outcome, RpcOutcome::Failed(FailReason::Timeout));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[tokio::test]
    async fn copilot_that_exits_closes_or_babbles_fails() {
        assert_eq!(
            read_quota(&fake("exit", None), LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
        assert_eq!(
            read_quota(&fake("close", None), LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
        let raw = format!("raw:{}", fixture_path("saida-invalida.txt").display());
        let outcome = read_quota(&fake(&raw, None), Duration::from_secs(3)).await;
        assert_eq!(outcome, RpcOutcome::Failed(FailReason::Unreadable));
    }
}
