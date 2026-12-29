//! Onde está o Grok Build (spec 012, research.md R3).
//!
//! Procura no PATH do usuário, relido a cada tentativa (no Windows, do
//! registro, como no Codex), para que instalar o CLI com o app aberto funcione
//! na próxima leitura. O AI Notch só executa o programa: não abre a pasta de
//! dados nem o login do Grok.

use std::ffi::{OsStr, OsString};

use super::rpc::Launch;

fn agent_stdio(program: std::path::PathBuf) -> Launch {
    Launch {
        program,
        args: vec![OsString::from("agent"), OsString::from("stdio")],
        env: Vec::new(),
    }
}

/// Procura o Grok nas pastas de `path_var`. `windows` escolhe os nomes de
/// arquivo (separado para os testes rodarem em qualquer sistema).
pub fn find_in(path_var: &OsStr, windows: bool) -> Option<Launch> {
    let names: &[&str] = if windows {
        &["grok.exe", "grok.cmd"]
    } else {
        &["grok"]
    };
    for dir in std::env::split_paths(path_var) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        for name in names {
            let exe = dir.join(name);
            if exe.is_file() {
                return Some(agent_stdio(exe));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-grok-loc-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_the_exe_first_with_fixed_arguments() {
        let (empty, both) = (temp("vazia"), temp("ambos"));
        std::fs::write(both.join("grok.cmd"), "").unwrap();
        std::fs::write(both.join("grok.exe"), "").unwrap();
        let path = std::env::join_paths([&empty, &both]).unwrap();
        let launch = find_in(&path, true).unwrap();
        assert_eq!(launch.program, both.join("grok.exe"));
        assert_eq!(launch.args, ["agent", "stdio"]);
        std::fs::remove_file(both.join("grok.exe")).unwrap();
        assert_eq!(find_in(&path, true).unwrap().program, both.join("grok.cmd"));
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
        std::fs::write(dir.join("grok"), "").unwrap();
        let path = std::env::join_paths([&dir]).unwrap();
        assert_eq!(find_in(&path, false).unwrap().program, dir.join("grok"));
        assert!(find_in(&path, true).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
