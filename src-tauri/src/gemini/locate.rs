//! Onde está o Antigravity CLI (spec 019).
//!
//! Procura no PATH do usuário, relido a cada tentativa (como no Codex), e nas
//! duas pastas em que os instaladores oficiais põem o `agy`: o atalho do
//! `winget` e a pasta do instalador em PowerShell. Assim, instalar com o app
//! aberto funciona na leitura seguinte. O AI Notch só executa o programa.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::cli_rpc::Launch;

/// Comando oficial, só de leitura: não roda o modelo.
pub const ARGS: [&str; 2] = ["usage", "--json"];

/// Pastas de instalação dentro de `%LOCALAPPDATA%`.
pub fn install_dirs(local_app_data: Option<&OsStr>) -> Vec<PathBuf> {
    let Some(base) = local_app_data.filter(|b| !b.is_empty()) else {
        return Vec::new();
    };
    let base = Path::new(base);
    vec![
        base.join("Microsoft").join("WinGet").join("Links"),
        base.join("agy").join("bin"),
    ]
}

/// Procura o `agy` no PATH e depois nas pastas extras. `windows` escolhe o
/// nome do arquivo (separado para os testes rodarem em qualquer sistema).
pub fn find_in(path_var: &OsStr, extra: &[PathBuf], windows: bool) -> Option<Launch> {
    let name = if windows { "agy.exe" } else { "agy" };
    std::env::split_paths(path_var)
        .filter(|d| !d.as_os_str().is_empty())
        .chain(extra.iter().cloned())
        .map(|dir| dir.join(name))
        .find(|exe| exe.is_file())
        .map(|program| Launch {
            program,
            args: ARGS.iter().map(OsString::from).collect(),
            env: Vec::new(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-gemini-loc-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_in_the_path_first_with_fixed_arguments() {
        let (in_path, extra) = (temp("path"), temp("extra"));
        std::fs::write(in_path.join("agy.exe"), "").unwrap();
        std::fs::write(extra.join("agy.exe"), "").unwrap();
        let path = std::env::join_paths([&in_path]).unwrap();
        let launch = find_in(&path, std::slice::from_ref(&extra), true).unwrap();
        assert_eq!(launch.program, in_path.join("agy.exe"));
        assert_eq!(launch.args, ARGS);
        // Fora do PATH (instalado com o app aberto): a pasta extra.
        let launch = find_in(OsStr::new(""), std::slice::from_ref(&extra), true).unwrap();
        assert_eq!(launch.program, extra.join("agy.exe"));
        for d in [in_path, extra] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn not_installed_is_none() {
        let dir = temp("nada");
        let path = std::env::join_paths([&dir]).unwrap();
        assert!(find_in(&path, std::slice::from_ref(&dir), true).is_none());
        assert!(find_in(OsStr::new(""), &[], false).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn install_dirs_are_the_winget_link_and_the_installer_folder() {
        let dirs = install_dirs(Some(OsStr::new("L")));
        assert_eq!(
            dirs,
            [
                Path::new("L")
                    .join("Microsoft")
                    .join("WinGet")
                    .join("Links"),
                Path::new("L").join("agy").join("bin"),
            ]
        );
        assert!(install_dirs(None).is_empty());
        assert!(install_dirs(Some(OsStr::new(""))).is_empty());
    }
}
