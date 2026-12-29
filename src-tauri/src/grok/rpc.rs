//! Conversa com o `grok agent stdio` (spec 012, research.md R2).
//!
//! Só dois pedidos: `initialize` e `_x.ai/billing`. Nenhuma sessão é aberta e
//! nada é pedido ao modelo, então a leitura não gasta a cota. O processo
//! (escondido, encerrado no fim ou no tempo limite, preso num Job Object no
//! Windows) fica em `crate::cli_rpc`. Nada que o Grok escreve vai para log.

use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncBufRead;
use tokio::process::ChildStdin;

use super::response;
pub use crate::cli_rpc::{FailReason, Launch};
use crate::cli_rpc::{send, wait_response, with_process};
use crate::provider::Outcome;

/// Métodos que o AI Notch pede ao Grok (FR-002). Os testes conferem.
pub const METHODS: [&str; 2] = ["initialize", "_x.ai/billing"];

#[derive(Debug, Clone, PartialEq)]
pub enum RpcOutcome {
    /// `result` de `_x.ai/billing`.
    Billing(Value),
    /// Erro JSON-RPC na leitura, já classificado. A mensagem do Grok é
    /// descartada aqui: nada dela sai deste módulo.
    Rejected(Outcome),
    Failed(FailReason),
}

pub async fn read_billing(launch: &Launch, timeout: Duration) -> RpcOutcome {
    with_process(
        launch,
        timeout,
        RpcOutcome::Failed,
        |mut stdin, mut reader| async move { converse(&mut stdin, &mut reader).await },
    )
    .await
}

async fn converse<R: AsyncBufRead + Unpin>(stdin: &mut ChildStdin, reader: &mut R) -> RpcOutcome {
    // O mesmo `initialize` que a sonda usou no Windows: o AI Notch não
    // oferece ler nem gravar arquivos, nem abrir terminal.
    let initialize = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": METHODS[0],
        "params": {
            "protocolVersion": 1,
            "clientCapabilities": {
                "fs": {"readTextFile": false, "writeTextFile": false},
                "terminal": false
            }
        },
    });
    if let Err(reason) = send(stdin, &initialize).await {
        return RpcOutcome::Failed(reason);
    }
    match wait_response(reader, 1).await {
        Ok(r) if r.get("result").is_some() => {}
        // Erro no `initialize` (protocolo que mudou): falha, nunca login.
        Ok(_) => return RpcOutcome::Failed(FailReason::Unreadable),
        Err(reason) => return RpcOutcome::Failed(reason),
    }
    let billing = json!({"jsonrpc": "2.0", "id": 2, "method": METHODS[1], "params": {}});
    if let Err(reason) = send(stdin, &billing).await {
        return RpcOutcome::Failed(reason);
    }
    match wait_response(reader, 2).await {
        Ok(r) => match r.get("result") {
            Some(result) => RpcOutcome::Billing(result.clone()),
            None => rejected(&r),
        },
        Err(reason) => RpcOutcome::Failed(reason),
    }
}

fn rejected(response: &Value) -> RpcOutcome {
    let error = &response["error"];
    RpcOutcome::Rejected(response::classify_error(
        error["code"].as_i64(),
        error["message"].as_str().unwrap_or_default(),
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::grok::fixtures::fixture_path;
    use std::ffi::OsString;
    use std::io::{BufRead, Write};

    const FAKE_MODE: &str = "AI_NOTCH_FAKE_GROK";
    const FAKE_LOG: &str = "AI_NOTCH_FAKE_GROK_LOG";

    /// Grok falso: o próprio executável de teste, chamado de novo com
    /// `AI_NOTCH_FAKE_GROK`. Nunca entra no instalador e nunca abre o Grok
    /// real. Modos: `fixture:<arquivo>`, `silent`, `exit` e `close`.
    #[test]
    fn fake_grok_entry() {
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
            std::thread::sleep(Duration::from_secs(3600));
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
                writeln!(out, "{next}").unwrap();
                out.flush().unwrap();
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
                "grok::rpc::tests::fake_grok_entry",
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
    async fn reads_billing_and_asks_nothing_of_the_model() {
        let dir = std::env::temp_dir().join(format!("ai-notch-grok-rpc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("pedidos.jsonl");
        let launch = fake(
            &format!("fixture:{}", fixture_path("billing-ok.jsonl").display()),
            Some(&log),
        );
        let RpcOutcome::Billing(result) = read_billing(&launch, LONG).await else {
            panic!("esperava a cota");
        };
        assert_eq!(result["config"]["creditUsagePercent"], 40.0);
        let sent: Vec<Value> = std::fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let methods: Vec<&str> = sent.iter().map(|r| r["method"].as_str().unwrap()).collect();
        assert_eq!(methods, METHODS);
        let caps = &sent[0]["params"]["clientCapabilities"];
        assert_eq!(caps["fs"]["readTextFile"], false);
        assert_eq!(caps["fs"]["writeTextFile"], false);
        assert_eq!(caps["terminal"], false);
        assert_eq!(sent[1]["params"], serde_json::json!({}));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn notifications_requests_and_banners_are_ignored() {
        let RpcOutcome::Billing(result) = read_billing(&fixture("notificacoes.jsonl"), LONG).await
        else {
            panic!("esperava a cota");
        };
        assert_eq!(result["config"]["creditUsagePercent"], 61);
    }

    #[tokio::test]
    async fn errors_are_classified() {
        assert_eq!(
            read_billing(&fixture("nao-logado.jsonl"), LONG).await,
            RpcOutcome::Rejected(Outcome::SignedOut)
        );
        assert_eq!(
            read_billing(&fixture("initialize-erro.jsonl"), LONG).await,
            RpcOutcome::Failed(FailReason::Unreadable)
        );
        assert_eq!(
            read_billing(&fixture("metodo-inexistente.jsonl"), LONG).await,
            RpcOutcome::Rejected(Outcome::Failed)
        );
    }

    #[tokio::test]
    async fn silent_grok_times_out() {
        let started = std::time::Instant::now();
        let outcome = read_billing(&fake("silent", None), Duration::from_secs(2)).await;
        assert_eq!(outcome, RpcOutcome::Failed(FailReason::Timeout));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[tokio::test]
    async fn grok_that_exits_closes_or_babbles_fails() {
        assert_eq!(
            read_billing(&fake("exit", None), LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
        assert_eq!(
            read_billing(&fake("close", None), LONG).await,
            RpcOutcome::Failed(FailReason::Exited)
        );
        let outcome = read_billing(&fixture("saida-invalida.txt"), Duration::from_secs(3)).await;
        assert!(matches!(outcome, RpcOutcome::Failed(_)), "{outcome:?}");
    }
}
