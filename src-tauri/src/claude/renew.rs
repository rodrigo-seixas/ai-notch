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

/// Pode renovar agora? Marca a vez quando pode (uma por `COOLDOWN`).
pub fn take_turn(last: &Mutex<Option<Instant>>, now: Instant) -> bool {
    let mut last = last.lock().unwrap();
    if let Some(at) = *last
        && now.duration_since(at) < COOLDOWN
    {
        return false;
    }
    *last = Some(now);
    true
}

static LAST: Mutex<Option<Instant>> = Mutex::new(None);

/// Resultado da renovação, só para o log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renewal {
    /// O Claude Code rodou e saiu.
    Ran,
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
            Renewal::Waiting => "renovacao=espera",
            Renewal::NotFound => "renovacao=sem-cli",
            Renewal::Failed => "renovacao=falhou",
        }
    }
}

/// Pede ao Claude Code que renove o acesso.
pub async fn run() -> Renewal {
    if !take_turn(&LAST, Instant::now()) {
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
    run_with(&launch, TIMEOUT).await
}

pub async fn run_with(launch: &Launch, timeout: Duration) -> Renewal {
    match crate::cli_rpc::run_to_end(launch, timeout).await {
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
    fn renews_at_most_once_per_cooldown() {
        let last = Mutex::new(None);
        let t0 = Instant::now();
        assert!(take_turn(&last, t0));
        assert!(!take_turn(&last, t0 + Duration::from_secs(60)));
        assert!(take_turn(&last, t0 + COOLDOWN));
    }

    #[test]
    fn details_name_the_result_without_account_data() {
        assert_eq!(Renewal::Ran.detail(), "renovacao=ok");
        assert_eq!(Renewal::Waiting.detail(), "renovacao=espera");
        assert_eq!(Renewal::NotFound.detail(), "renovacao=sem-cli");
        assert_eq!(Renewal::Failed.detail(), "renovacao=falhou");
    }
}
