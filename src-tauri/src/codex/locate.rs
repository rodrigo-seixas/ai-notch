//! Onde está o Codex CLI (spec 005, research.md R2).
//!
//! Procura no PATH do usuário, relido a cada tentativa (no Windows, do
//! registro), para que instalar o CLI com o app aberto funcione na próxima
//! leitura. Ordem em cada pasta: `codex.exe`; depois a instalação do npm
//! (`codex.cmd`), indo direto ao executável nativo do pacote quando ele existe.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use super::rpc::Launch;

/// Pacote nativo do npm para esta máquina: (pacote, alvo).
fn native_package() -> (&'static str, &'static str) {
    if cfg!(target_arch = "aarch64") {
        ("codex-win32-arm64", "aarch64-pc-windows-msvc")
    } else {
        ("codex-win32-x64", "x86_64-pc-windows-msvc")
    }
}

/// Executável nativo dentro de uma instalação global do npm (`dir` é a pasta
/// do `codex.cmd`). O npm pode deixar o pacote aninhado ou no mesmo nível.
fn npm_native(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let (package, target) = native_package();
    let root = dir.join("node_modules").join("@openai").join("codex");
    let tail = |base: PathBuf| {
        base.join("@openai")
            .join(package)
            .join("vendor")
            .join(target)
            .join("bin")
            .join("codex.exe")
    };
    [
        tail(root.join("node_modules")),
        tail(dir.join("node_modules")),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .map(|exe| (exe, root.clone()))
}

fn app_server(program: PathBuf) -> Launch {
    Launch {
        program,
        args: vec![OsString::from("app-server")],
        env: Vec::new(),
    }
}

/// Procura o Codex nas pastas de `path_var`. `windows` escolhe os nomes de
/// arquivo (separado para os testes rodarem em qualquer sistema).
pub fn find_in(path_var: &OsStr, windows: bool) -> Option<Launch> {
    for dir in std::env::split_paths(path_var) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        if !windows {
            let exe = dir.join("codex");
            if exe.is_file() {
                return Some(app_server(exe));
            }
            continue;
        }
        let exe = dir.join("codex.exe");
        if exe.is_file() {
            return Some(app_server(exe));
        }
        let cmd = dir.join("codex.cmd");
        if cmd.is_file() {
            if let Some((native, root)) = npm_native(&dir) {
                // O mesmo ambiente que o `codex.cmd` do npm passaria.
                let mut launch = app_server(native);
                launch.env = vec![
                    ("CODEX_MANAGED_BY_NPM".into(), "1".into()),
                    ("CODEX_MANAGED_PACKAGE_ROOT".into(), root.into_os_string()),
                ];
                return Some(launch);
            }
            // Sem o executável nativo: o Windows abre o `.cmd` pelo cmd.exe,
            // com o argumento fixo escapado pelo próprio Rust.
            return Some(app_server(cmd));
        }
    }
    None
}

/// PATH atual do usuário: no Windows, o do registro (máquina e usuário), que
/// já inclui o que foi instalado depois de o app abrir; fora dele, o do processo.
pub fn current_path() -> OsString {
    #[cfg(windows)]
    if let Some(path) = registry::path() {
        return path;
    }
    std::env::var_os("PATH").unwrap_or_default()
}

#[cfg(windows)]
mod registry {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
    };

    fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// Lê um valor de texto; `REG_EXPAND_SZ` volta já expandido.
    fn read(root: HKEY, key: &str, name: &str) -> Option<OsString> {
        let (key, name) = (wide(key), wide(name));
        let mut size: u32 = 0;
        // SAFETY: primeira chamada só pede o tamanho; a segunda escreve no
        // buffer do tamanho informado.
        unsafe {
            let status = RegGetValueW(
                root,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            );
            if status != ERROR_SUCCESS || size == 0 {
                return None;
            }
            // O texto expandido pode ser maior que o tamanho pedido antes:
            // tenta de novo com o tamanho novo.
            for _ in 0..3 {
                let mut buf = vec![0u16; (size as usize).div_ceil(2) + 1];
                size = (buf.len() * 2) as u32;
                let status = RegGetValueW(
                    root,
                    key.as_ptr(),
                    name.as_ptr(),
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut size,
                );
                if status == ERROR_MORE_DATA {
                    continue;
                }
                if status != ERROR_SUCCESS {
                    return None;
                }
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                return Some(OsString::from_wide(&buf[..len]));
            }
            None
        }
    }

    pub fn path() -> Option<OsString> {
        let machine = read(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            "Path",
        );
        let user = read(HKEY_CURRENT_USER, "Environment", "Path");
        let mut parts: Vec<OsString> = machine.into_iter().chain(user).collect();
        if parts.is_empty() {
            return None;
        }
        // O PATH do processo entra por último, para não perder nada.
        if let Some(process) = std::env::var_os("PATH") {
            parts.push(process);
        }
        let mut joined = OsString::new();
        for (i, part) in parts.iter().enumerate() {
            if i > 0 {
                joined.push(";");
            }
            joined.push(part);
        }
        Some(joined)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ai-notch-locate-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }

    fn path_of(dirs: &[&Path]) -> OsString {
        std::env::join_paths(dirs).unwrap()
    }

    #[test]
    fn nothing_found_is_none() {
        let dir = temp("vazio");
        assert_eq!(find_in(&path_of(&[&dir]), true), None);
        assert_eq!(find_in(&path_of(&[&dir]), false), None);
        assert_eq!(find_in(OsStr::new(""), true), None);
    }

    #[test]
    fn exe_comes_first_with_the_fixed_argument() {
        let a = temp("exe-a");
        let b = temp("exe-b");
        touch(&a.join("codex.cmd"));
        touch(&b.join("codex.exe"));
        // Primeira pasta do PATH ganha, como no terminal.
        let launch = find_in(&path_of(&[&b, &a]), true).unwrap();
        assert_eq!(launch.program, b.join("codex.exe"));
        assert_eq!(launch.args, vec![OsString::from("app-server")]);
    }

    #[test]
    fn npm_install_goes_to_the_native_executable() {
        let npm = temp("npm");
        touch(&npm.join("codex.cmd"));
        let (package, target) = native_package();
        let native = npm
            .join("node_modules/@openai/codex/node_modules/@openai")
            .join(package)
            .join("vendor")
            .join(target)
            .join("bin/codex.exe");
        touch(&native);
        let launch = find_in(&path_of(&[&npm]), true).unwrap();
        assert_eq!(launch.program, native);
        assert_eq!(launch.args, vec![OsString::from("app-server")]);
        assert!(
            launch
                .env
                .iter()
                .any(|(k, v)| k == "CODEX_MANAGED_BY_NPM" && v == "1")
        );
    }

    #[test]
    fn npm_hoisted_package_is_found_too() {
        let npm = temp("npm-hoisted");
        touch(&npm.join("codex.cmd"));
        let (package, target) = native_package();
        let native = npm
            .join("node_modules/@openai")
            .join(package)
            .join("vendor")
            .join(target)
            .join("bin/codex.exe");
        touch(&native);
        assert_eq!(find_in(&path_of(&[&npm]), true).unwrap().program, native);
    }

    #[test]
    fn npm_without_native_falls_back_to_the_cmd() {
        let npm = temp("npm-cmd");
        touch(&npm.join("codex.cmd"));
        let launch = find_in(&path_of(&[&npm]), true).unwrap();
        assert_eq!(launch.program, npm.join("codex.cmd"));
        assert_eq!(launch.args, vec![OsString::from("app-server")]);
    }

    #[test]
    fn installed_after_the_app_opened_is_found_on_the_next_search() {
        let dir = temp("depois");
        let path = path_of(&[&dir]);
        assert_eq!(find_in(&path, false), None);
        touch(&dir.join("codex"));
        assert_eq!(find_in(&path, false).unwrap().program, dir.join("codex"));
    }
}
