//! Renovação do acesso do Claude Code pelo próprio Claude Code (spec 020).
//!
//! O acesso que o Claude Code guarda dura poucas horas, e só ele o renova,
//! quando roda. O AI Notch só lê o arquivo de login: nunca escreve nele nem
//! usa o token de renovação. Quando o acesso vence, o app pede ao Claude Code
//! oficial `claude -p "/usage"`: o `/usage` consulta o consumo no servidor
//! (sem rodar o modelo), e para isso o Claude Code renova o acesso e o grava.
//! Confirmado no Windows do Rodrigo em 02/01/2027 (Claude Code 2.1.358).
//!
//! A saída do comando é ignorada: o consumo continua vindo da leitura de
//! sempre, com o acesso novo.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::cli_rpc::Launch;

/// Comando oficial que renova o acesso sem rodar o modelo.
pub const ARGS: [&str; 2] = ["-p", "/usage"];

/// Tempo limite da renovação (o `/usage` leva alguns segundos).
pub const TIMEOUT: Duration = Duration::from_secs(60);

/// Intervalo mínimo entre duas renovações: se o login do Claude Code acabou
/// de vez, o app não fica abrindo o Claude Code a cada leitura.
pub const COOLDOWN: Duration = Duration::from_secs(30 * 60);

/// Pastas em que os instaladores oficiais põem o `claude`, além do PATH:
/// o instalador nativo (`%USERPROFILE%\.local\bin`) e o npm (`%APPDATA%\npm`).
pub fn install_dirs(user_profile: Option<&OsStr>, app_data: Option<&OsStr>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = user_profile.filter(|h| !h.is_empty()) {
        dirs.push(Path::new(home).join(".local").join("bin"));
    }
    if let Some(data) = app_data.filter(|d| !d.is_empty()) {
        dirs.push(Path::new(data).join("npm"));
    }
    dirs
}

/// Procura o Claude Code no PATH e depois nas pastas extras. `windows`
/// escolhe os nomes (separado para os testes rodarem em qualquer sistema).
pub fn find_in(path_var: &OsStr, extra: &[PathBuf], windows: bool) -> Option<Launch> {
    let names: &[&str] = if windows {
        &["claude.exe", "claude.cmd"]
    } else {
        &["claude"]
    };
    std::env::split_paths(path_var)
        .filter(|d| !d.as_os_str().is_empty())
        .chain(extra.iter().cloned())
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|exe| exe.is_file())
        .map(|program| Launch {
            program,
            args: ARGS.iter().map(OsString::from).collect(),
            env: Vec::new(),
        })
}

/// Espera depois de uma renovação que falhou (sem rede na hora do logon,
/// por exemplo): o intervalo normal de leitura, não os 30 min (revisão de QA).
pub const RETRY_AFTER_FAILURE: Duration = Duration::from_secs(5 * 60);

/// Última renovação e se o Claude Code rodou até o fim.
pub type Last = Mutex<Option<(Instant, bool)>>;

/// Pode renovar agora? Depois de uma que rodou, espera `COOLDOWN`; depois de
/// uma que falhou, `RETRY_AFTER_FAILURE`.
pub fn may_run(last: &Last, now: Instant) -> bool {
    match *last.lock().unwrap() {
        Some((at, ran)) => {
            let wait = if ran { COOLDOWN } else { RETRY_AFTER_FAILURE };
            now.duration_since(at) >= wait
        }
        None => true,
    }
}

/// Guarda o resultado de uma renovação que chegou a abrir o Claude Code.
pub fn record(last: &Last, now: Instant, result: Renewal) {
    if matches!(result, Renewal::Ran | Renewal::Failed) {
        *last.lock().unwrap() = Some((now, result == Renewal::Ran));
    }
}

static LAST: Last = Mutex::new(None);

/// Resultado da renovação, só para o log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renewal {
    /// O Claude Code rodou e saiu.
    Ran,
    /// Rodou, mas o acesso continuou recusado (login encerrado de vez).
    NoEffect,
    /// Rodou há pouco: espera o intervalo.
    Waiting,
    /// O Claude Code não está instalado (ou não foi achado).
    NotFound,
    /// Não abriu, passou do tempo ou saiu com erro.
    Failed,
}

impl Renewal {
    pub fn detail(self) -> &'static str {
        match self {
            Renewal::Ran => "renovacao=ok",
            Renewal::NoEffect => "renovacao=sem-efeito",
            Renewal::Waiting => "renovacao=espera",
            Renewal::NotFound => "renovacao=sem-cli",
            Renewal::Failed => "renovacao=falhou",
        }
    }
}

/// Pede ao Claude Code que renove o acesso.
pub async fn run() -> Renewal {
    if !may_run(&LAST, Instant::now()) {
        return Renewal::Waiting;
    }
    let path = crate::codex::locate::current_path();
    let extra = install_dirs(
        std::env::var_os("USERPROFILE").as_deref(),
        std::env::var_os("APPDATA").as_deref(),
    );
    let Some(mut launch) = find_in(&path, &extra, cfg!(windows)) else {
        return Renewal::NotFound;
    };
    launch.env.push((OsString::from("PATH"), path));
    // Pasta própria e vazia: o Claude Code grava a sessão na pasta em que roda
    // e lê o CLAUDE.md dela. Sem isso, herdaria a pasta do app (no início com
    // o Windows, `C:\Windows\System32`) e poluiria o `/resume` (revisão de QA).
    let dir = std::env::temp_dir().join("ai-notch-claude-renew");
    let dir = std::fs::create_dir_all(&dir).ok().map(|_| dir);
    run_throttled(&launch, dir.as_deref()).await
}

/// Roda a renovação respeitando a espera entre duas, que vale também para a
/// do WSL (spec 024).
pub async fn run_throttled(launch: &Launch, dir: Option<&Path>) -> Renewal {
    if !may_run(&LAST, Instant::now()) {
        return Renewal::Waiting;
    }
    let result = run_with(launch, TIMEOUT, dir).await;
    record(&LAST, Instant::now(), result);
    result
}

pub async fn run_with(launch: &Launch, timeout: Duration, dir: Option<&Path>) -> Renewal {
    match crate::cli_rpc::run_to_end_in(launch, timeout, dir).await {
        Ok(done) if done.success => Renewal::Ran,
        _ => Renewal::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ai-notch-claude-renew-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_claude_in_the_path_then_in_the_install_folders() {
        let (in_path, extra) = (temp("path"), temp("extra"));
        std::fs::write(in_path.join("claude.cmd"), "").unwrap();
        std::fs::write(extra.join("claude.exe"), "").unwrap();
        let path = std::env::join_paths([&in_path]).unwrap();
        let launch = find_in(&path, std::slice::from_ref(&extra), true).unwrap();
        assert_eq!(launch.program, in_path.join("claude.cmd"));
        assert_eq!(launch.args, ARGS);
        let launch = find_in(OsStr::new(""), std::slice::from_ref(&extra), true).unwrap();
        assert_eq!(launch.program, extra.join("claude.exe"));
        assert!(find_in(OsStr::new(""), &[], true).is_none());
        for d in [in_path, extra] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn install_folders_are_the_official_ones() {
        let dirs = install_dirs(
            Some(OsStr::new("C:\\Users\\r")),
            Some(OsStr::new("C:\\Users\\r\\AppData\\Roaming")),
        );
        assert_eq!(
            dirs,
            vec![
                Path::new("C:\\Users\\r").join(".local").join("bin"),
                Path::new("C:\\Users\\r\\AppData\\Roaming").join("npm"),
            ]
        );
        assert!(install_dirs(None, Some(OsStr::new(""))).is_empty());
    }

    #[test]
    fn the_command_is_the_read_only_usage_and_never_a_prompt() {
        // `/usage` é tratado pelo próprio Claude Code, sem ir ao modelo.
        assert_eq!(ARGS, ["-p", "/usage"]);
    }

    #[test]
    fn renews_at_most_once_per_cooldown_but_retries_sooner_after_a_failure() {
        let last: Last = Mutex::new(None);
        let t0 = Instant::now();
        assert!(may_run(&last, t0));
        record(&last, t0, Renewal::Ran);
        assert!(!may_run(&last, t0 + RETRY_AFTER_FAILURE));
        assert!(may_run(&last, t0 + COOLDOWN));
        // Sem rede no logon: tenta de novo na leitura seguinte, não em 30 min.
        record(&last, t0, Renewal::Failed);
        assert!(!may_run(&last, t0 + Duration::from_secs(60)));
        assert!(may_run(&last, t0 + RETRY_AFTER_FAILURE));
        // Sem o Claude Code instalado, nada é marcado.
        let fresh: Last = Mutex::new(None);
        record(&fresh, t0, Renewal::NotFound);
        assert!(may_run(&fresh, t0));
    }

    #[test]
    fn the_exe_wins_over_the_npm_cmd_in_the_same_folder() {
        let dir = temp("both");
        std::fs::write(dir.join("claude.cmd"), "").unwrap();
        std::fs::write(dir.join("claude.exe"), "").unwrap();
        std::fs::write(dir.join("claude"), "").unwrap();
        let path = std::env::join_paths([&dir]).unwrap();
        assert_eq!(
            find_in(&path, &[], true).unwrap().program,
            dir.join("claude.exe")
        );
        std::fs::remove_file(dir.join("claude.exe")).unwrap();
        std::fs::remove_file(dir.join("claude.cmd")).unwrap();
        // O script sem extensão do npm não abre no Windows: fica de fora.
        assert!(find_in(&path, &[], true).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    fn block<T>(f: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[cfg(unix)]
    fn sh(script: &str) -> Launch {
        Launch {
            program: PathBuf::from("/bin/sh"),
            args: vec!["-c".into(), script.into()],
            env: Vec::new(),
        }
    }

    #[cfg(unix)]
    #[test]
    fn only_a_clean_exit_counts_as_renewed() {
        let short = Duration::from_secs(5);
        assert_eq!(block(run_with(&sh("exit 0"), short, None)), Renewal::Ran);
        assert_eq!(block(run_with(&sh("exit 1"), short, None)), Renewal::Failed);
        assert_eq!(
            block(run_with(&sh("sleep 5"), Duration::from_millis(200), None)),
            Renewal::Failed
        );
        let missing = Launch {
            program: PathBuf::from("/nao/existe/claude"),
            args: Vec::new(),
            env: Vec::new(),
        };
        assert_eq!(block(run_with(&missing, short, None)), Renewal::Failed);
    }

    #[cfg(unix)]
    #[test]
    fn runs_in_its_own_empty_folder() {
        let dir = temp("cwd");
        let marker = dir.join("rodou-aqui");
        let _ = std::fs::remove_file(&marker);
        let r = block(run_with(
            &sh("touch rodou-aqui"),
            Duration::from_secs(5),
            Some(&dir),
        ));
        assert_eq!(r, Renewal::Ran);
        assert!(marker.is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn details_name_the_result_without_account_data() {
        assert_eq!(Renewal::Ran.detail(), "renovacao=ok");
        assert_eq!(Renewal::NoEffect.detail(), "renovacao=sem-efeito");
        assert_eq!(Renewal::Waiting.detail(), "renovacao=espera");
        assert_eq!(Renewal::NotFound.detail(), "renovacao=sem-cli");
        assert_eq!(Renewal::Failed.detail(), "renovacao=falhou");
    }
}
