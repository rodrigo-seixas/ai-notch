//! Claude Code instalado no WSL (spec 024).
//!
//! Só entra em cena quando não há login do Claude no Windows e o usuário não
//! definiu `CLAUDE_CONFIG_DIR`. O login é lido pela pasta de rede do WSL
//! (`\\wsl$\<distribuição>\...`), só leitura, como no Windows.
//!
//! O app nunca liga uma distribuição parada: abrir a pasta de rede dela a
//! ligaria, e com ela a máquina virtual do WSL. Por isso toda leitura começa
//! pela lista das que já estão rodando.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::credentials::{self, LoginError};
use super::renew::{self, Renewal};
use crate::cli_rpc::{self, Launch};

/// Tempo limite de cada pergunta ao `wsl.exe`.
const TIMEOUT: Duration = Duration::from_secs(10);
/// Sem login encontrado, procura de novo só depois disto: o laço passa a cada
/// 30 s por uma IA sem login.
pub const SEARCH_EVERY: Duration = Duration::from_secs(5 * 60);
/// Pasta da renovação dentro da distribuição.
const RENEW_DIR: &str = "~/.cache/ai-notch/claude-renew";
/// Pasta de rede do WSL, aceita no Windows 10 e no 11.
const SHARE: &str = r"\\wsl$";

/// Como falar com o WSL: o `wsl.exe` do Windows e a pasta de rede dele. Os
/// testes trocam os dois.
#[derive(Debug, Clone)]
pub struct Wsl {
    pub program: PathBuf,
    pub share: PathBuf,
    /// Distribuições registradas no Windows.
    pub registered: Vec<String>,
}

/// Login encontrado: a distribuição e o arquivo, visto do Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub distro: String,
    pub file: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Login(Place),
    /// Havia login numa distribuição que agora está parada.
    Stopped,
    Nothing,
}

#[derive(Debug, Default)]
pub struct Search {
    known: Option<Place>,
    last_miss: Option<Instant>,
}

static SEARCH: Mutex<Search> = Mutex::new(Search {
    known: None,
    last_miss: None,
});

/// Nome de distribuição que pode virar argumento e pasta: o Windows só aceita
/// letras, números, ponto, traço e sublinhado. As do Docker não têm usuário.
pub fn is_usable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(['.', '-'])
        && !name.starts_with("docker-desktop")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Nomes em `wsl --list --running --quiet`, só os registrados: sem nenhuma
/// rodando, o `wsl.exe` escreve uma frase no lugar. Versões antigas ignoram
/// `WSL_UTF8` e respondem em UTF-16: os bytes nulos saem.
pub fn running_names(stdout: &str, registered: &[String]) -> Vec<String> {
    let clean = stdout.replace(['\0', '\u{FEFF}'], "");
    clean
        .lines()
        .map(str::trim)
        .filter(|n| is_usable_name(n) && registered.iter().any(|r| r == n))
        .map(str::to_string)
        .collect()
}

/// Arquivo de login visto do Windows, a partir do `HOME` dentro do Linux.
/// Um caminho estranho não é usado.
pub fn login_file(share: &Path, distro: &str, home: &str) -> Option<PathBuf> {
    let home = home.trim_end_matches(['\r', '\n']);
    let parts: Vec<&str> = home.strip_prefix('/')?.split('/').collect();
    let odd = |p: &&str| {
        p.is_empty() || *p == "." || *p == ".." || p.contains(['\\', ':', '\0', '\n', '\r'])
    };
    if parts.iter().any(odd) {
        return None;
    }
    let mut file = share.join(distro);
    file.extend(parts);
    Some(file.join(".claude").join(credentials::FILE_NAME))
}

impl Wsl {
    /// O WSL deste computador; `None` sem nenhuma distribuição registrada.
    /// Sem ela o `wsl.exe` não é chamado: no Windows sem WSL, ele ofereceria
    /// a instalação.
    fn here() -> Option<Self> {
        let registered: Vec<String> = registered_distros()
            .into_iter()
            .filter(|n| is_usable_name(n))
            .collect();
        let root = std::env::var_os("SystemRoot")?;
        let program = Path::new(&root).join("System32").join("wsl.exe");
        (!registered.is_empty() && program.is_file()).then(|| Wsl {
            program,
            share: PathBuf::from(SHARE),
            registered,
        })
    }

    fn launch(&self, args: &[&str]) -> Launch {
        Launch {
            program: self.program.clone(),
            args: args.iter().map(OsString::from).collect(),
            env: vec![("WSL_UTF8".into(), "1".into())],
        }
    }

    async fn ask(&self, args: &[&str]) -> Option<String> {
        cli_rpc::run_to_end(&self.launch(args), TIMEOUT)
            .await
            .ok()
            .filter(|done| done.success)
            .map(|done| done.stdout)
    }

    async fn running(&self) -> Vec<String> {
        let out = self.ask(&["--list", "--running", "--quiet"]).await;
        running_names(&out.unwrap_or_default(), &self.registered)
    }

    /// Comando que renova o acesso dentro da distribuição: o mesmo da spec
    /// 020. O shell é interativo para achar o `claude` instalado pelo nvm, que
    /// só entra no PATH pelo `.bashrc`. Roda numa pasta própria dentro do
    /// `HOME`: o Claude Code obedece à configuração da pasta em que abre, e
    /// numa pasta aberta a todos, como `/tmp`, outro usuário poderia pôr uma.
    pub fn renew_launch(&self, distro: &str) -> Launch {
        let command = format!(
            "mkdir -p {RENEW_DIR} && cd {RENEW_DIR} && claude {}",
            renew::ARGS.join(" ")
        );
        self.launch(&["--distribution", distro, "--exec", "bash", "-lic", &command])
    }

    /// Procura o login nas distribuições que estão rodando.
    pub async fn find(&self, search: &Mutex<Search>, now: Instant) -> Found {
        let known = {
            let s = search.lock().unwrap();
            let wait = s
                .last_miss
                .is_some_and(|at| now.duration_since(at) < SEARCH_EVERY);
            if s.known.is_none() && wait {
                return Found::Nothing;
            }
            s.known.clone()
        };
        let running = self.running().await;
        if let Some(place) = known {
            if !running.contains(&place.distro) {
                return Found::Stopped;
            }
            // Ilegível agora pode ser só um instante: continua sendo ela.
            if login_state(&place.file).await != Some(LoginError::Missing) {
                return Found::Login(place);
            }
        }
        // Um login válido vale mais que um vencido; um arquivo que não dá para
        // ler não esconde o de outra distribuição.
        let mut found = None;
        for distro in running {
            let args = ["--distribution", &distro, "--exec", "printenv", "HOME"];
            let file = self
                .ask(&args)
                .await
                .and_then(|home| login_file(&self.share, &distro, &home));
            let Some(file) = file else { continue };
            match login_state(&file).await {
                None => {
                    found = Some(Place { distro, file });
                    break;
                }
                Some(LoginError::Expired) if found.is_none() => {
                    found = Some(Place { distro, file });
                }
                _ => {}
            }
        }
        let mut s = search.lock().unwrap();
        s.last_miss = found.is_none().then_some(now);
        s.known = found.clone();
        found.map_or(Found::Nothing, Found::Login)
    }
}

/// O que impede o uso do login; `None` se ele é válido.
async fn login_state(file: &Path) -> Option<LoginError> {
    credentials::read_in_time(file, super::client::now_ms())
        .await
        .err()
}

/// Procura no WSL deste computador.
pub async fn find() -> Found {
    match Wsl::here() {
        Some(wsl) => wsl.find(&SEARCH, Instant::now()).await,
        None => Found::Nothing,
    }
}

/// Pede ao Claude Code da distribuição que renove o acesso.
pub async fn renew(distro: &str) -> Renewal {
    match Wsl::here() {
        Some(wsl) => renew::run_throttled(&wsl.renew_launch(distro), None).await,
        None => Renewal::NotFound,
    }
}

/// Distribuições registradas para o usuário, lidas do registro do Windows:
/// não liga nada nem abre programa.
#[cfg(windows)]
fn registered_distros() -> Vec<String> {
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW,
        RegOpenKeyExW,
    };
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let root = wide(r"Software\Microsoft\Windows\CurrentVersion\Lxss");
    let value = wide("DistributionName");
    let mut names = Vec::new();
    // SAFETY: textos terminados em nulo, buffers locais com o tamanho
    // informado em cada chamada, e a chave é fechada no fim.
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, root.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            return names;
        }
        for index in 0..64 {
            let mut sub = [0u16; 256];
            let mut len = sub.len() as u32;
            let status = RegEnumKeyExW(
                key,
                index,
                sub.as_mut_ptr(),
                &mut len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if status != 0 {
                break;
            }
            let mut name = [0u16; 256];
            let mut bytes = size_of_val(&name) as u32;
            let status = RegGetValueW(
                key,
                sub.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                name.as_mut_ptr().cast(),
                &mut bytes,
            );
            if status == 0 {
                let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                names.push(String::from_utf16_lossy(&name[..end]));
            }
        }
        RegCloseKey(key);
    }
    names
}

#[cfg(not(windows))]
fn registered_distros() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn running_list_in_utf8_utf16_or_with_a_message() {
        let registered = names(&["Ubuntu", "Ubuntu-24.04", "Debian"]);
        assert_eq!(
            running_names("Ubuntu\r\nUbuntu-24.04\r\n", &registered),
            ["Ubuntu", "Ubuntu-24.04"]
        );
        // UTF-16 lido como bytes: cada letra seguida de um nulo.
        let utf16: String = "Debian\r\n".chars().flat_map(|c| [c, '\0']).collect();
        assert_eq!(running_names(&utf16, &registered), ["Debian"]);
        assert!(running_names("There are no running distributions.\n", &registered).is_empty());
        // Só as registradas contam.
        assert!(running_names("Outra\n", &registered).is_empty());
    }

    #[test]
    fn names_that_could_be_an_option_or_a_path_are_refused() {
        for bad in [
            "",
            "-e",
            "..",
            "a/b",
            r"a\b",
            "a b",
            "docker-desktop",
            "docker-desktop-data",
        ] {
            assert!(!is_usable_name(bad), "{bad}");
        }
        assert!(is_usable_name("Ubuntu-24.04"));
    }

    #[test]
    fn login_file_stays_inside_the_distro() {
        let share = Path::new("share");
        assert_eq!(
            login_file(share, "Ubuntu", "/home/ana\n"),
            Some(
                share
                    .join("Ubuntu")
                    .join("home")
                    .join("ana")
                    .join(".claude")
                    .join(credentials::FILE_NAME)
            )
        );
        for bad in [
            "",
            "home/ana",
            "/",
            "/home/../../x",
            "/home//x",
            "/a\\b",
            "/c:/x",
        ] {
            assert_eq!(login_file(share, "Ubuntu", bad), None, "{bad}");
        }
    }

    #[test]
    fn renewal_runs_the_same_command_inside_the_distro() {
        let wsl = Wsl {
            program: "wsl.exe".into(),
            share: "share".into(),
            registered: names(&["Ubuntu"]),
        };
        let launch = wsl.renew_launch("Ubuntu");
        // A lista inteira: a pasta é do usuário, nunca `/tmp`.
        assert_eq!(
            launch.args,
            [
                "--distribution",
                "Ubuntu",
                "--exec",
                "bash",
                "-lic",
                "mkdir -p ~/.cache/ai-notch/claude-renew && cd ~/.cache/ai-notch/claude-renew && claude -p /usage",
            ]
        );
    }

    /// Um `wsl.exe` de mentira: um script que responde a lista e o HOME, e
    /// anota cada chamada.
    #[cfg(unix)]
    struct Fake {
        dir: PathBuf,
        wsl: Wsl,
        search: Mutex<Search>,
    }

    #[cfg(unix)]
    impl Fake {
        fn new(name: &str) -> Self {
            use std::os::unix::fs::PermissionsExt;
            let dir = std::env::temp_dir()
                .join(format!("ai-notch-claude-wsl-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let program = dir.join("wsl.sh");
            let d = dir.display();
            std::fs::write(
                &program,
                format!(
                    "#!/bin/sh\necho \"$*\" >> {d}/calls\ncase \"$1\" in\n--list) cat {d}/running ;;\n*) echo \"/home/$2\" ;;\nesac\n"
                ),
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
            let wsl = Wsl {
                program,
                share: dir.join("share"),
                registered: names(&["Debian", "Ubuntu"]),
            };
            let fake = Fake {
                dir,
                wsl,
                search: Default::default(),
            };
            fake.running("");
            fake
        }

        fn running(&self, list: &str) {
            std::fs::write(self.dir.join("running"), list).unwrap();
        }

        /// Login sintético do usuário com o nome da distribuição.
        fn login(&self, distro: &str) -> PathBuf {
            self.write(distro, 4_102_444_800_000)
        }

        fn write(&self, distro: &str, expires_at: i64) -> PathBuf {
            let file = login_file(&self.wsl.share, distro, &format!("/home/{distro}")).unwrap();
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            let json = format!(
                r#"{{"claudeAiOauth":{{"accessToken":"sk-ant-oat01-FIXTURE","expiresAt":{expires_at}}}}}"#
            );
            std::fs::write(&file, json).unwrap();
            file
        }

        fn calls(&self) -> usize {
            std::fs::read_to_string(self.dir.join("calls"))
                .unwrap_or_default()
                .lines()
                .count()
        }

        async fn find(&self, now: Instant) -> Found {
            self.wsl.find(&self.search, now).await
        }
    }

    #[cfg(unix)]
    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn finds_the_login_in_the_distro_that_has_one() {
        let fake = Fake::new("acha");
        let file = fake.login("Ubuntu");
        fake.running("Debian\nUbuntu\n");
        let place = Place {
            distro: "Ubuntu".into(),
            file,
        };
        let now = Instant::now();
        assert_eq!(fake.find(now).await, Found::Login(place.clone()));
        // Da segunda vez, só confere se ela está rodando.
        let before = fake.calls();
        assert_eq!(fake.find(now).await, Found::Login(place));
        assert_eq!(fake.calls(), before + 1);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_valid_login_wins_over_a_broken_or_expired_one() {
        let fake = Fake::new("escolhe");
        fake.running("Debian\nUbuntu\n");
        let broken = fake.login("Debian");
        std::fs::write(&broken, "{").unwrap();
        // Só o ilegível: não é login, e não fica guardado.
        let now = Instant::now();
        assert_eq!(fake.find(now).await, Found::Nothing);
        let is_ubuntu = |f: Found| matches!(f, Found::Login(p) if p.distro == "Ubuntu");
        // Um vencido ainda serve: a renovação cuida dele.
        fake.write("Ubuntu", 1);
        assert!(is_ubuntu(fake.find(now + SEARCH_EVERY).await));
        // Vencido na primeira, válido na segunda: vale o válido.
        *fake.search.lock().unwrap() = Search::default();
        fake.write("Debian", 1);
        fake.login("Ubuntu");
        assert!(is_ubuntu(fake.find(now).await));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_stopped_distro_is_never_touched() {
        let fake = Fake::new("parada");
        fake.login("Ubuntu");
        let now = Instant::now();
        // Parada desde o começo: só a lista é consultada.
        assert_eq!(fake.find(now).await, Found::Nothing);
        assert_eq!(fake.calls(), 1);
        // Ligou, e depois parou: a última leitura continua valendo.
        fake.running("Ubuntu\n");
        let later = now + SEARCH_EVERY;
        assert!(matches!(fake.find(later).await, Found::Login(_)));
        fake.running("There are no running distributions.\n");
        let before = fake.calls();
        assert_eq!(fake.find(later).await, Found::Stopped);
        assert_eq!(fake.calls(), before + 1);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn without_a_login_it_searches_only_every_five_minutes() {
        let fake = Fake::new("espera");
        fake.running("Ubuntu\n");
        let now = Instant::now();
        assert_eq!(fake.find(now).await, Found::Nothing);
        let before = fake.calls();
        let soon = now + SEARCH_EVERY - Duration::from_secs(1);
        assert_eq!(fake.find(soon).await, Found::Nothing);
        assert_eq!(fake.calls(), before, "nenhum processo aberto na espera");
        // Saiu do login no WSL: volta a procurar.
        let file = fake.login("Ubuntu");
        let later = now + SEARCH_EVERY;
        assert!(matches!(fake.find(later).await, Found::Login(_)));
        std::fs::remove_file(file).unwrap();
        assert_eq!(fake.find(later).await, Found::Nothing);
    }
}
