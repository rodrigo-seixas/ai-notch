//! Conversa com o `codex app-server` (spec 005, research.md R3 e R7).
//!
//! O processo roda escondido, com argumentos fixos e sem saída de erro, e é
//! encerrado ao fim de cada leitura ou no tempo limite. No Windows ele fica
//! preso num Job Object: fechar o job encerra o Codex e os filhos dele, mesmo
//! se o AI Notch for fechado à força. Nada que o Codex escreve vai para log.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};

use super::response;
use crate::provider::Outcome;

/// Linha maior que isso é tratada como ilegível (research.md R7).
const MAX_LINE: usize = 1024 * 1024;
/// Espera para o Codex sair sozinho depois da resposta.
const EXIT_GRACE: Duration = Duration::from_secs(2);
/// Espera pela resposta de `account/read`, para um Codex que não responde
/// não transformar um login pendente em falha por tempo.
const ACCOUNT_WAIT: Duration = Duration::from_secs(5);

/// Como abrir o Codex. Em produção, `args` é sempre só `app-server`.
#[derive(Debug, Clone, PartialEq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailReason {
    /// Não conseguiu abrir o programa.
    Spawn,
    /// Passou do tempo limite.
    Timeout,
    /// Fechou a saída antes de responder.
    Exited,
    /// Linha grande demais ou resposta sem o formato JSON-RPC.
    Unreadable,
}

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
    let mut command = Command::new(&launch.program);
    command
        .args(&launch.args)
        .envs(launch.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // Pode ter dados da conta, e um pipe que ninguém lê trava o processo.
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW: nenhuma janela de console pisca.
        command.creation_flags(0x0800_0000);
    }
    let Ok(mut child) = command.spawn() else {
        return RpcOutcome::Failed(FailReason::Spawn);
    };
    #[cfg(windows)]
    let _job = job::Job::new().filter(|j| j.assign(&child));
    let outcome = match tokio::time::timeout(timeout, converse(&mut child, version)).await {
        Ok(outcome) => outcome,
        Err(_) => RpcOutcome::Failed(FailReason::Timeout),
    };
    finish(child).await;
    outcome
}

/// Fecha a entrada e espera o Codex sair; se não sair, encerra.
async fn finish(mut child: Child) {
    drop(child.stdin.take());
    if tokio::time::timeout(EXIT_GRACE, child.wait())
        .await
        .is_err()
    {
        let _ = child.start_kill();
        let _ = child.wait().await;
    }
}

async fn converse(child: &mut Child, version: &str) -> RpcOutcome {
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return RpcOutcome::Failed(FailReason::Spawn);
    };
    let mut reader = BufReader::new(stdout);
    let initialize = json!({
        "id": 1,
        "method": "initialize",
        "params": {"clientInfo": {"name": "ai_notch", "title": "AI Notch", "version": version}},
    });
    if let Err(reason) = send(&mut stdin, &initialize).await {
        return RpcOutcome::Failed(reason);
    }
    match wait_response(&mut reader, 1).await {
        Ok(r) if r.get("result").is_some() => {}
        Ok(_) => return RpcOutcome::Failed(FailReason::Unreadable),
        Err(reason) => return RpcOutcome::Failed(reason),
    }
    let requests = [
        json!({"method": "initialized"}),
        json!({"id": 2, "method": "account/rateLimits/read", "params": {"excludeResetCreditDetails": true}}),
    ];
    for request in &requests {
        if let Err(reason) = send(&mut stdin, request).await {
            return RpcOutcome::Failed(reason);
        }
    }
    let limits = match wait_response(&mut reader, 2).await {
        Ok(r) => r,
        Err(reason) => return RpcOutcome::Failed(reason),
    };
    if let Some(result) = limits.get("result") {
        return RpcOutcome::Limits(result.clone());
    }
    let message = limits["error"]["message"].as_str().unwrap_or_default();
    // Só depois de um erro JSON-RPC: há conta? Sem pedir renovação.
    let account_read = json!({"id": 3, "method": "account/read", "params": {}});
    let has_account = match send(&mut stdin, &account_read).await {
        Ok(()) => tokio::time::timeout(ACCOUNT_WAIT, wait_response(&mut reader, 3))
            .await
            .ok()
            .and_then(Result::ok)
            .and_then(|r| r.get("result").and_then(response::has_account)),
        Err(_) => None,
    };
    RpcOutcome::Rejected(response::classify_error(message, has_account))
}

async fn send(stdin: &mut ChildStdin, message: &Value) -> Result<(), FailReason> {
    let mut line = message.to_string();
    line.push('\n');
    stdin
        .write_all(line.as_bytes())
        .await
        .map_err(|_| FailReason::Exited)?;
    stdin.flush().await.map_err(|_| FailReason::Exited)
}

/// Lê até a resposta do `id`. Só conta como resposta a mensagem com `id`,
/// sem `method` e com `result` ou `error`. Notificações, pedidos do servidor
/// e linhas que não são JSON são ignorados.
async fn wait_response<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    id: u64,
) -> Result<Value, FailReason> {
    loop {
        let Some(line) = next_line(reader).await? else {
            return Err(FailReason::Exited);
        };
        let Ok(value) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let is_response = value.get("method").is_none()
            && value.get("id").and_then(Value::as_u64) == Some(id)
            && (value.get("result").is_some() || value.get("error").is_some());
        if is_response {
            return Ok(value);
        }
    }
}

/// Próxima linha, sem passar de `MAX_LINE`. `None` quando a saída fechou.
async fn next_line<R: AsyncBufRead + Unpin>(reader: &mut R) -> Result<Option<Vec<u8>>, FailReason> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().await.map_err(|_| FailReason::Exited)?;
        if available.is_empty() {
            return Ok((!line.is_empty()).then_some(line));
        }
        let (chunk, done) = match available.iter().position(|&b| b == b'\n') {
            Some(i) => (&available[..i], i + 1),
            None => (available, available.len()),
        };
        let found = done != available.len() || available.last() == Some(&b'\n');
        line.extend_from_slice(chunk);
        reader.consume(done);
        if line.len() > MAX_LINE {
            return Err(FailReason::Unreadable);
        }
        if found {
            return Ok(Some(line));
        }
    }
}

#[cfg(windows)]
mod job {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    /// Job que encerra todos os processos dele quando é fechado.
    pub struct Job(HANDLE);

    // O handle é só um identificador do sistema; pode mudar de thread.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        pub fn new() -> Option<Self> {
            // SAFETY: chamadas Win32 com ponteiros nulos permitidos e uma
            // estrutura zerada do tamanho informado.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    return None;
                }
                let job = Job(handle);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                (ok != 0).then_some(job)
            }
        }

        pub fn assign(&self, child: &tokio::process::Child) -> bool {
            let Some(process) = child.raw_handle() else {
                return false;
            };
            // SAFETY: os dois handles são válidos enquanto `self` e `child` vivem.
            unsafe { AssignProcessToJobObject(self.0, process as HANDLE) != 0 }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: handle criado por `CreateJobObjectW` e fechado uma vez.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::codex::fixtures::fixture_path;
    use std::io::{BufRead, Write};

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

    #[tokio::test]
    async fn huge_line_is_unreadable() {
        let mut reader = BufReader::new(std::io::Cursor::new(vec![b'x'; MAX_LINE + 10]));
        assert_eq!(next_line(&mut reader).await, Err(FailReason::Unreadable));
        let mut ok = BufReader::new(std::io::Cursor::new(b"a\nbc".to_vec()));
        assert_eq!(next_line(&mut ok).await, Ok(Some(b"a".to_vec())));
        assert_eq!(next_line(&mut ok).await, Ok(Some(b"bc".to_vec())));
        assert_eq!(next_line(&mut ok).await, Ok(None));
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
