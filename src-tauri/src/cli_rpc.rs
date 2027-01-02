//! Conversa JSON-RPC com um CLI oficial aberto escondido (spec 005, research.md
//! R3 e R7; reaproveitado pelo Grok na spec 012).
//!
//! O processo roda escondido, com argumentos fixos e sem saída de erro, e é
//! encerrado ao fim de cada leitura ou no tempo limite. No Windows ele fica
//! preso num Job Object: fechar o job encerra o CLI e os filhos dele, mesmo se
//! o AI Notch for fechado à força. Nada que o CLI escreve vai para log.

use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

/// Linha maior que isso é tratada como ilegível (research.md R7).
pub const MAX_LINE: usize = 1024 * 1024;
/// Espera para o CLI sair sozinho depois da resposta.
const EXIT_GRACE: Duration = Duration::from_secs(2);

/// Como abrir o CLI. Em produção, `args` é sempre fixo.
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

/// Abre o CLI, entrega a entrada e a saída para `talk` e encerra o processo
/// no fim ou no tempo limite. `fail` converte uma falha do processo no
/// resultado de quem chamou.
pub async fn with_process<T, F, Fut>(
    launch: &Launch,
    timeout: Duration,
    fail: fn(FailReason) -> T,
    talk: F,
) -> T
where
    F: FnOnce(ChildStdin, BufReader<ChildStdout>) -> Fut,
    Fut: Future<Output = T>,
{
    // A saída de erro pode ter dados da conta, e um pipe que ninguém lê
    // trava o processo.
    let Ok(mut child) = command(launch, Stdio::null()).spawn() else {
        return fail(FailReason::Spawn);
    };
    #[cfg(windows)]
    let _job = job::Job::new().filter(|j| j.assign(&child));
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        finish(child).await;
        return fail(FailReason::Spawn);
    };
    // A entrada vai junto com `talk`: quando a conversa termina (ou o tempo
    // acaba), ela fecha e o CLI percebe que pode sair.
    let outcome = match tokio::time::timeout(timeout, talk(stdin, BufReader::new(stdout))).await {
        Ok(outcome) => outcome,
        Err(_) => fail(FailReason::Timeout),
    };
    finish(child).await;
    outcome
}

/// Comando escondido, com os argumentos e o ambiente de `launch`.
fn command(launch: &Launch, stderr: Stdio) -> Command {
    let mut command = Command::new(&launch.program);
    command
        .args(&launch.args)
        .envs(launch.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW: nenhuma janela de console pisca.
        command.creation_flags(0x0800_0000);
    }
    command
}

/// O que um CLI de um comando só escreveu (spec 019). Fica só na memória:
/// quem chama classifica e nunca manda o texto para o log.
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

/// Roda um comando que responde e sai sozinho (`agy usage --json`), sem
/// entrada, escondido e preso ao Job Object como os outros. Cada saída é
/// limitada a `MAX_LINE`; passou disso, `Unreadable`.
pub async fn run_to_end(launch: &Launch, timeout: Duration) -> Result<Finished, FailReason> {
    run_to_end_in(launch, timeout, None).await
}

/// `run_to_end` numa pasta de trabalho escolhida (spec 020: o Claude Code
/// grava a sessão na pasta em que roda).
pub async fn run_to_end_in(
    launch: &Launch,
    timeout: Duration,
    dir: Option<&std::path::Path>,
) -> Result<Finished, FailReason> {
    use std::sync::{Arc, Mutex};
    use tokio::io::AsyncReadExt;
    let mut command = command(launch, Stdio::piped());
    command.stdin(Stdio::null());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    let Ok(mut child) = command.spawn() else {
        return Err(FailReason::Spawn);
    };
    #[cfg(windows)]
    let _job = job::Job::new().filter(|j| j.assign(&child));
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        finish(child).await;
        return Err(FailReason::Spawn);
    };
    // Cada saída vai para um buffer compartilhado: se um processo filho do CLI
    // segurar o pipe aberto depois que o CLI saiu, o que já chegou vale.
    type Buffer = Arc<Mutex<Vec<u8>>>;
    fn collect<R: tokio::io::AsyncRead + Unpin + Send + 'static>(
        mut r: R,
        buf: Buffer,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut chunk = [0u8; 8192];
            while let Ok(n) = r.read(&mut chunk).await {
                if n == 0 {
                    break;
                }
                let mut b = buf.lock().unwrap();
                b.extend_from_slice(&chunk[..n]);
                // Um byte a mais que o limite já mostra que passou dele.
                if b.len() > MAX_LINE {
                    break;
                }
            }
        })
    }
    let (out, err): (Buffer, Buffer) = Default::default();
    let mut readers = [collect(stdout, out.clone()), collect(stderr, err.clone())];
    let waited = tokio::time::timeout(timeout, async {
        let status = child.wait().await.map_err(|_| FailReason::Exited)?;
        // O CLI saiu: as saídas terminam logo, ou ficam como estão.
        let _ = tokio::time::timeout(EXIT_GRACE, async {
            for r in &mut readers {
                let _ = r.await;
            }
        })
        .await;
        Ok::<_, FailReason>(status.success())
    })
    .await;
    for r in &readers {
        r.abort();
    }
    finish(child).await;
    let success = match waited {
        Ok(result) => result?,
        Err(_) => return Err(FailReason::Timeout),
    };
    let text = |buf: &Buffer| {
        let b = buf.lock().unwrap();
        if b.len() > MAX_LINE {
            Err(FailReason::Unreadable)
        } else {
            Ok(String::from_utf8_lossy(&b).into_owned())
        }
    };
    Ok(Finished {
        stdout: text(&out)?,
        stderr: text(&err)?,
        success,
    })
}

/// Espera o CLI sair; se não sair, encerra.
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

pub async fn send(stdin: &mut ChildStdin, message: &Value) -> Result<(), FailReason> {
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
pub async fn wait_response<R: AsyncBufRead + Unpin>(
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
pub async fn next_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
) -> Result<Option<Vec<u8>>, FailReason> {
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

/// Como `send`, com o cabeçalho `Content-Length` do LSP (Copilot CLI, spec 018).
pub async fn send_framed(stdin: &mut ChildStdin, message: &Value) -> Result<(), FailReason> {
    let body = message.to_string();
    let framed = format!("Content-Length: {}\r\n\r\n{body}", body.len());
    stdin
        .write_all(framed.as_bytes())
        .await
        .map_err(|_| FailReason::Exited)?;
    stdin.flush().await.map_err(|_| FailReason::Exited)
}

/// Como `wait_response`, lendo mensagens com cabeçalho `Content-Length`.
/// Corpo maior que `MAX_LINE` ou cabeçalho sem tamanho: ilegível.
pub async fn wait_framed_response<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    id: u64,
) -> Result<Value, FailReason> {
    loop {
        let Some(body) = next_framed(reader).await? else {
            return Err(FailReason::Exited);
        };
        let Ok(value) = serde_json::from_slice::<Value>(&body) else {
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

/// Próxima mensagem com cabeçalho. `None` quando a saída fechou antes dela.
pub async fn next_framed<R: AsyncBufRead + Unpin>(
    reader: &mut R,
) -> Result<Option<Vec<u8>>, FailReason> {
    let mut length: Option<usize> = None;
    loop {
        let Some(line) = next_line(reader).await? else {
            return Ok(None);
        };
        let line = String::from_utf8_lossy(&line);
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            if length.is_some() {
                break;
            }
            // Linha vazia solta antes do cabeçalho: ignora.
            continue;
        }
        // O cabeçalho pode vir colado num aviso sem quebra de linha.
        if let Some(at) = line.to_ascii_lowercase().find("content-length:") {
            let value = &line[at + "content-length:".len()..];
            length = Some(value.trim().parse().map_err(|_| FailReason::Unreadable)?);
        }
    }
    let length = length.unwrap_or_default();
    if length > MAX_LINE {
        return Err(FailReason::Unreadable);
    }
    let mut body = vec![0u8; length];
    tokio::io::AsyncReadExt::read_exact(reader, &mut body)
        .await
        .map_err(|_| FailReason::Exited)?;
    Ok(Some(body))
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
mod tests {
    use super::*;

    #[tokio::test]
    async fn huge_line_is_unreadable() {
        let mut reader = BufReader::new(std::io::Cursor::new(vec![b'x'; MAX_LINE + 10]));
        assert_eq!(next_line(&mut reader).await, Err(FailReason::Unreadable));
        let mut ok = BufReader::new(std::io::Cursor::new(b"a\nbc".to_vec()));
        assert_eq!(next_line(&mut ok).await, Ok(Some(b"a".to_vec())));
        assert_eq!(next_line(&mut ok).await, Ok(Some(b"bc".to_vec())));
        assert_eq!(next_line(&mut ok).await, Ok(None));
    }

    #[tokio::test]
    async fn framed_messages_are_read_by_length() {
        let text = "Content-Length: 7\r\n\r\n{\"a\":1}\r\nContent-Length: 2\r\n\r\n{}";
        let mut reader = BufReader::new(std::io::Cursor::new(text.as_bytes().to_vec()));
        assert_eq!(
            next_framed(&mut reader).await,
            Ok(Some(b"{\"a\":1}".to_vec()))
        );
        assert_eq!(next_framed(&mut reader).await, Ok(Some(b"{}".to_vec())));
        assert_eq!(next_framed(&mut reader).await, Ok(None));
        let huge = format!("Content-Length: {}\r\n\r\n", MAX_LINE + 1);
        let mut reader = BufReader::new(std::io::Cursor::new(huge.into_bytes()));
        assert_eq!(next_framed(&mut reader).await, Err(FailReason::Unreadable));
        let mut reader =
            BufReader::new(std::io::Cursor::new(b"Content-Length: x\r\n\r\n".to_vec()));
        assert_eq!(next_framed(&mut reader).await, Err(FailReason::Unreadable));
        let mut reader = BufReader::new(std::io::Cursor::new(
            b"Content-Length: 9\r\n\r\n{}".to_vec(),
        ));
        assert_eq!(next_framed(&mut reader).await, Err(FailReason::Exited));
        // Linha vazia solta, aviso numa linha e aviso colado no cabeçalho.
        let text = "\r\naviso qualquer\r\nwarn: xContent-Length: 2\r\n\r\n{}";
        let mut reader = BufReader::new(std::io::Cursor::new(text.as_bytes().to_vec()));
        assert_eq!(next_framed(&mut reader).await, Ok(Some(b"{}".to_vec())));
    }

    #[tokio::test]
    async fn missing_program_fails_to_spawn() {
        let launch = Launch {
            program: PathBuf::from("/caminho/que/nao/existe/cli"),
            args: vec!["x".into()],
            env: Vec::new(),
        };
        let got = with_process(&launch, Duration::from_secs(5), Err, |_, _| async {
            Ok::<(), FailReason>(())
        })
        .await;
        assert_eq!(got, Err(FailReason::Spawn));
    }
}
