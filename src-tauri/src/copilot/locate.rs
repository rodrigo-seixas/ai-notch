//! Onde está o Copilot CLI (spec 018).
//!
//! Procura no PATH do usuário, relido a cada tentativa (no Windows, do
//! registro, como no Codex), para que instalar o CLI com o app aberto funcione
//! na próxima leitura. O AI Notch só executa o programa: não abre a pasta de
//! dados nem o login do Copilot.

use std::ffi::{OsStr, OsString};

use super::rpc::Launch;

/// Os mesmos argumentos do SDK oficial: servidor sem interface, sem procurar
/// atualização (que travava a leitura no Windows) e pela entrada e saída.
pub const ARGS: [&str; 3] = ["--headless", "--no-auto-update", "--stdio"];

fn server(program: std::path::PathBuf) -> Launch {
    Launch {
        program,
        args: ARGS.iter().map(OsString::from).collect(),
        env: Vec::new(),
    }
}

/// Procura o Copilot nas pastas. O npm também instala um `copilot.ps1`, que
/// o Windows não abre como programa: fica de fora.
/// Procura nas pastas de `path_var`. `windows` escolhe os nomes de
/// arquivo (separado para os testes rodarem em qualquer sistema).
pub fn find_in(path_var: &OsStr, windows: bool) -> Option<Launch> {
    let names: &[&str] = if windows {
        &["copilot.exe", "copilot.cmd"]
    } else {
        &["copilot"]
    };
    for dir in std::env::split_paths(path_var) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        for name in names {
            let exe = dir.join(name);
            if exe.is_file() {
                return Some(server(exe));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ai-notch-copilot-loc-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_the_exe_first_with_fixed_arguments() {
        let (empty, both) = (temp("vazia"), temp("ambos"));
        std::fs::write(both.join("copilot.cmd"), "").unwrap();
        std::fs::write(both.join("copilot.exe"), "").unwrap();
        let path = std::env::join_paths([&empty, &both]).unwrap();
        let launch = find_in(&path, true).unwrap();
        assert_eq!(launch.program, both.join("copilot.exe"));
        assert_eq!(launch.args, ARGS);
        std::fs::write(both.join("copilot.ps1"), "").unwrap();
        std::fs::remove_file(both.join("copilot.exe")).unwrap();
        std::fs::remove_file(both.join("copilot.cmd")).unwrap();
        assert!(
            find_in(&path, true).is_none(),
            "o .ps1 não abre como programa"
        );
        std::fs::write(both.join("copilot.cmd"), "").unwrap();
        assert_eq!(
            find_in(&path, true).unwrap().program,
            both.join("copilot.cmd")
        );
        for d in [empty, both] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn not_installed_is_none() {
        let dir = temp("nada");
        let path = std::env::join_paths([&dir]).unwrap();
        assert!(find_in(&path, true).is_none());
        assert!(find_in(&path, false).is_none());
        assert!(find_in(OsStr::new(""), true).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn other_systems_look_for_the_bare_name() {
        let dir = temp("unix");
        std::fs::write(dir.join("copilot"), "").unwrap();
        let path = std::env::join_paths([&dir]).unwrap();
        assert_eq!(find_in(&path, false).unwrap().program, dir.join("copilot"));
        assert!(find_in(&path, true).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
