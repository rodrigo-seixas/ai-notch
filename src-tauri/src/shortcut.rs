//! Atalho de teclado global para mostrar e esconder o notch (spec 004b,
//! história 2; research.md R3, R4 e R5).
//!
//! O texto do atalho (`Ctrl+Alt+N`) é lido e validado aqui; o registro no
//! Windows usa `RegisterHotKey` na janela do notch, cujo subclass recebe o
//! `WM_HOTKEY` (`window_region.rs`). A troca de atalho segue a ordem soltar,
//! registrar e, se o sistema recusar, voltar ao anterior.

// Fora do Windows o registro é um stub: a conversão para o Win32 só é
// usada nos testes.
#![cfg_attr(not(windows), allow(dead_code))]

use std::fmt;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime};

use crate::preferences::{Mode, Preferences};

/// Id do atalho na janela do notch (o único que o app registra).
pub const HOTKEY_ID: i32 = 0x4E54; // "NT"

/// Flags do `RegisterHotKey` (winuser.h), repetidas aqui para a conversão
/// ser testável fora do Windows.
const MOD_ALT: u32 = 0x0001;
const MOD_CONTROL: u32 = 0x0002;
const MOD_SHIFT: u32 = 0x0004;
const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

/// Teclas que o AltGr usa no teclado ABNT2 (research.md R4): Ctrl+Alt com
/// elas roubaria "/", "?", "°", "₢", "¹", "²", "³", "£", "¢" e "¬".
const ALTGR_KEYS: [Key; 10] = [
    Key::Letter('Q'),
    Key::Letter('W'),
    Key::Letter('E'),
    Key::Letter('C'),
    Key::Digit(1),
    Key::Digit(2),
    Key::Digit(3),
    Key::Digit(4),
    Key::Digit(5),
    Key::Digit(6),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Letter(char),
    Digit(u8),
    Function(u8),
}

impl Key {
    fn parse(text: &str) -> Option<Key> {
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_uppercase() => Some(Key::Letter(c)),
            (Some(c), None) if c.is_ascii_digit() => Some(Key::Digit(c as u8 - b'0')),
            _ => {
                let n: u8 = text.strip_prefix('F')?.parse().ok()?;
                // F12 fica reservada ao depurador pelo Windows.
                ((1..=24).contains(&n) && n != 12).then_some(Key::Function(n))
            }
        }
    }

    /// Código virtual da tecla (VK_*).
    pub fn virtual_key(self) -> u32 {
        match self {
            Key::Letter(c) => c as u32,
            Key::Digit(d) => 0x30 + d as u32,
            Key::Function(n) => 0x70 + (n as u32 - 1),
        }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Key::Letter(c) => write!(f, "{c}"),
            Key::Digit(d) => write!(f, "{d}"),
            Key::Function(n) => write!(f, "F{n}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: Key,
}

impl Shortcut {
    /// Lê `Ctrl+Alt+N` (modificadoras em qualquer ordem, sem repetir) e
    /// valida a regra do FR-007.
    pub fn parse(text: &str) -> Option<Shortcut> {
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let key = Key::parse(parts.pop()?)?;
        let mut s = Shortcut {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
            key,
        };
        for part in parts {
            let flag = match part {
                "Ctrl" => &mut s.ctrl,
                "Alt" => &mut s.alt,
                "Shift" => &mut s.shift,
                "Win" => &mut s.win,
                _ => return None,
            };
            if *flag {
                return None;
            }
            *flag = true;
        }
        s.is_allowed().then_some(s)
    }

    fn is_allowed(&self) -> bool {
        let has_modifier = self.ctrl || self.alt || self.shift || self.win;
        let altgr = self.ctrl && self.alt && ALTGR_KEYS.contains(&self.key);
        has_modifier && !altgr
    }

    /// Flags do `RegisterHotKey`, sem repetição enquanto a tecla fica
    /// apertada.
    pub fn modifiers(&self) -> u32 {
        let mut m = MOD_NOREPEAT;
        if self.ctrl {
            m |= MOD_CONTROL;
        }
        if self.alt {
            m |= MOD_ALT;
        }
        if self.shift {
            m |= MOD_SHIFT;
        }
        if self.win {
            m |= MOD_WIN;
        }
        m
    }
}

/// Texto canônico: modificadoras na ordem Ctrl, Alt, Shift, Win.
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (on, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.win, "Win"),
        ] {
            if on {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

/// Quem fala com o sistema; o falso dos testes decide o que aceitar.
pub trait Registrar {
    fn register(&mut self, shortcut: &Shortcut) -> bool;
    fn unregister(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutError {
    /// Fora das regras do FR-007.
    Invalid,
    /// O sistema recusou: outro app já usa a combinação (FR-008).
    InUse,
}

/// Atalho registrado agora e o resultado das últimas tentativas
/// (data-model.md → Estado do atalho no runtime).
#[derive(Debug, Default)]
pub struct ShortcutState {
    pub registered: Option<Shortcut>,
    /// O atalho salvo não está registrado (falhou na abertura, ao voltar da
    /// pausa ou ao voltar ao anterior): o aviso fica até dar certo.
    pub failed: bool,
    /// Resultado da última gravação recusada; some na próxima tentativa.
    pub notice: Option<ShortcutError>,
    /// Solto enquanto a tela de Configurações grava uma combinação.
    pub paused: bool,
}

impl ShortcutState {
    /// Registra o atalho salvo ao abrir o app; a falha fica guardada para o
    /// aviso das Configurações.
    pub fn start(&mut self, reg: &mut impl Registrar, saved: Option<Shortcut>) {
        self.registered = None;
        self.notice = None;
        self.failed = false;
        if let Some(s) = saved {
            if reg.register(&s) {
                self.registered = Some(s);
            } else {
                self.failed = true;
            }
        }
    }

    /// Troca o atalho na ordem soltar, registrar e voltar ao anterior se o
    /// sistema recusar (research.md R3). `None` remove o atalho.
    pub fn replace(
        &mut self,
        reg: &mut impl Registrar,
        next: Option<Shortcut>,
    ) -> Result<(), ShortcutError> {
        let previous = self.registered.take();
        reg.unregister();
        self.paused = false;
        self.notice = None;
        let Some(next) = next else {
            self.failed = false;
            return Ok(());
        };
        if reg.register(&next) {
            self.registered = Some(next);
            self.failed = false;
            Ok(())
        } else {
            if let Some(p) = previous {
                if reg.register(&p) {
                    self.registered = Some(p);
                } else {
                    self.failed = true;
                }
            }
            self.notice = Some(ShortcutError::InUse);
            Err(ShortcutError::InUse)
        }
    }

    /// Texto fora das regras: não troca nada, e o atalho solto pela gravação
    /// volta.
    pub fn reject_invalid(&mut self, reg: &mut impl Registrar) {
        self.resume(reg);
        self.notice = Some(ShortcutError::Invalid);
    }

    /// Solta o atalho durante a gravação, para a combinação chegar à tela.
    pub fn pause(&mut self, reg: &mut impl Registrar) {
        self.notice = None;
        if self.registered.is_some() && !self.paused {
            reg.unregister();
            self.paused = true;
        }
    }

    /// Volta a registrar o atalho depois de cancelar a gravação (ou de a
    /// janela de Configurações fechar no meio dela).
    pub fn resume(&mut self, reg: &mut impl Registrar) {
        self.notice = None;
        if !self.paused {
            return;
        }
        self.paused = false;
        if let Some(s) = self.registered
            && !reg.register(&s)
        {
            self.registered = None;
            self.failed = true;
        }
    }
}

/// O que o atalho faz (research.md R5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Arrastando o notch: nada.
    Ignore,
    /// Alterna "Mostrar notch", como a bandeja.
    ToggleVisible,
    /// Notch fechado pela bandeja no modo escondido: liga e mostra inteiro.
    ShowAndReveal,
    /// Modo escondido: a máquina de aparecer do notch alterna.
    Reveal,
}

/// `covered`: um app está em tela cheia no monitor do notch. O atalho mudaria
/// uma preferência sem o usuário ver o resultado (spec 022, FR-005).
pub fn shortcut_action(prefs: &Preferences, dragging: bool, covered: bool) -> Action {
    if dragging || covered {
        Action::Ignore
    } else if !prefs.visible {
        match prefs.visibility.mode {
            Mode::Hover => Action::ShowAndReveal,
            Mode::Always => Action::ToggleVisible,
        }
    } else {
        match prefs.visibility.mode {
            Mode::Hover => Action::Reveal,
            Mode::Always => Action::ToggleVisible,
        }
    }
}

/// Estado do atalho guardado pelo app.
pub type ShortcutRuntime = Mutex<ShortcutState>;

/// Registrador do Windows na janela do notch.
#[cfg(windows)]
pub struct Win32Registrar {
    hwnd: windows_sys::Win32::Foundation::HWND,
}

#[cfg(windows)]
impl Registrar for Win32Registrar {
    fn register(&mut self, shortcut: &Shortcut) -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::RegisterHotKey;
        // SAFETY: `hwnd` é a janela viva do notch, e esta chamada roda na
        // thread principal, dona dela (comando síncrono ou `setup`).
        unsafe {
            RegisterHotKey(
                self.hwnd,
                HOTKEY_ID,
                shortcut.modifiers(),
                shortcut.key.virtual_key(),
            ) != 0
        }
    }

    fn unregister(&mut self) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
        // SAFETY: mesmas condições de `register`; soltar um id que não está
        // registrado só devolve erro.
        unsafe {
            UnregisterHotKey(self.hwnd, HOTKEY_ID);
        }
    }
}

/// Fora do Windows não há atalho global: tudo é aceito e nada acontece.
#[cfg(not(windows))]
pub struct Win32Registrar;

#[cfg(not(windows))]
impl Registrar for Win32Registrar {
    fn register(&mut self, _shortcut: &Shortcut) -> bool {
        true
    }
    fn unregister(&mut self) {}
}

/// Registrador da janela do notch, se ela existir.
pub fn registrar<R: Runtime>(app: &AppHandle<R>) -> Option<Win32Registrar> {
    let window = app.get_webview_window(crate::notch_window::NOTCH_LABEL)?;
    #[cfg(windows)]
    {
        let hwnd = window.hwnd().ok()?;
        Some(Win32Registrar {
            hwnd: hwnd.0 as windows_sys::Win32::Foundation::HWND,
        })
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        Some(Win32Registrar)
    }
}

/// Botão principal do mouse apertado: arraste em andamento (FR-010).
pub fn mouse_button_down() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
        // SAFETY: só lê uma configuração do sistema e o estado de uma tecla.
        unsafe {
            // Botões trocados (canhoto): o botão principal é o direito físico.
            let primary = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
                VK_RBUTTON
            } else {
                VK_LBUTTON
            };
            GetAsyncKeyState(primary as i32) < 0
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::Visibility;

    #[test]
    fn parse_and_display_are_inverse_and_normalize_the_order() {
        for text in ["Ctrl+Alt+N", "Alt+5", "Shift+Win+F11", "Ctrl+F1", "Win+F24"] {
            assert_eq!(Shortcut::parse(text).unwrap().to_string(), text);
        }
        assert_eq!(
            Shortcut::parse("Alt+Ctrl+N").unwrap().to_string(),
            "Ctrl+Alt+N"
        );
    }

    #[test]
    fn combinations_outside_the_rules_are_refused() {
        for text in [
            "N",
            "Ctrl+",
            "Ctrl+Ç",
            "Ctrl+F25",
            "Ctrl+F12",
            "Ctrl+Alt+Q",
            "Ctrl+Alt+2",
            "Ctrl+Ctrl+N",
            "Hyper+N",
            "ctrl+n",
            "",
        ] {
            assert_eq!(Shortcut::parse(text), None, "{text}");
        }
        // AltGr só conta com Ctrl e Alt juntos.
        assert!(Shortcut::parse("Ctrl+Q").is_some());
        assert!(Shortcut::parse("Ctrl+Shift+2").is_some());
    }

    #[test]
    fn modifiers_and_virtual_key_match_winuser() {
        let s = Shortcut::parse("Ctrl+Alt+N").unwrap();
        assert_eq!(s.modifiers(), MOD_NOREPEAT | MOD_CONTROL | MOD_ALT);
        assert_eq!(s.key.virtual_key(), 0x4E);
        assert_eq!(Shortcut::parse("Win+7").unwrap().key.virtual_key(), 0x37);
        assert_eq!(Shortcut::parse("Shift+F1").unwrap().key.virtual_key(), 0x70);
        assert_eq!(
            Shortcut::parse("Shift+F24").unwrap().key.virtual_key(),
            0x87
        );
    }

    /// Registrador falso: recusa as combinações em `taken` e anota as
    /// chamadas.
    #[derive(Default)]
    struct Fake {
        taken: Vec<String>,
        active: Option<String>,
        calls: Vec<String>,
    }

    impl Registrar for Fake {
        fn register(&mut self, s: &Shortcut) -> bool {
            self.calls.push(format!("register {s}"));
            // Como o Windows: um id já registrado não aceita outro.
            if self.active.is_some() || self.taken.contains(&s.to_string()) {
                return false;
            }
            self.active = Some(s.to_string());
            true
        }
        fn unregister(&mut self) {
            self.calls.push("unregister".into());
            self.active = None;
        }
    }

    fn sc(text: &str) -> Shortcut {
        Shortcut::parse(text).unwrap()
    }

    #[test]
    fn refusal_keeps_the_previous_shortcut() {
        let mut reg = Fake {
            taken: vec!["Ctrl+Alt+M".into()],
            ..Default::default()
        };
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        assert_eq!(
            st.replace(&mut reg, Some(sc("Ctrl+Alt+M"))),
            Err(ShortcutError::InUse)
        );
        assert_eq!(st.registered, Some(sc("Ctrl+Alt+N")));
        assert_eq!(reg.active.as_deref(), Some("Ctrl+Alt+N"));
        // Recusa da troca: o anterior continua, sem o aviso de "não funciona".
        assert_eq!(st.notice, Some(ShortcutError::InUse));
        assert!(!st.failed);
        // A próxima gravação limpa o aviso.
        st.pause(&mut reg);
        assert_eq!(st.notice, None);
    }

    #[test]
    fn recording_the_same_combination_again_is_not_in_use() {
        let mut reg = Fake::default();
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        assert_eq!(st.replace(&mut reg, Some(sc("Ctrl+Alt+N"))), Ok(()));
        assert_eq!(st.notice, None);
        // Soltou antes de registrar de novo.
        assert_eq!(
            reg.calls,
            ["register Ctrl+Alt+N", "unregister", "register Ctrl+Alt+N"]
        );
    }

    #[test]
    fn clearing_releases_the_shortcut() {
        let mut reg = Fake::default();
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        assert_eq!(st.replace(&mut reg, None), Ok(()));
        assert_eq!(st.registered, None);
        assert_eq!(reg.active, None);
    }

    #[test]
    fn failure_at_startup_is_kept_for_the_settings_warning() {
        let mut reg = Fake {
            taken: vec!["Ctrl+Alt+N".into()],
            ..Default::default()
        };
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        assert_eq!(st.registered, None);
        assert!(st.failed);
        // Uma gravação inválida não apaga o aviso da abertura.
        st.reject_invalid(&mut reg);
        assert!(st.failed);
        assert_eq!(st.notice, Some(ShortcutError::Invalid));
        // Sem atalho salvo, sem aviso.
        st.start(&mut reg, None);
        assert!(!st.failed);
    }

    #[test]
    fn pause_and_resume_release_and_register_again() {
        let mut reg = Fake::default();
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        st.pause(&mut reg);
        assert_eq!(reg.active, None);
        assert!(st.paused);
        st.resume(&mut reg);
        assert_eq!(reg.active.as_deref(), Some("Ctrl+Alt+N"));
        assert!(!st.paused);
        // Gravar uma combinação nova direto da pausa também funciona.
        st.pause(&mut reg);
        assert_eq!(st.replace(&mut reg, Some(sc("Ctrl+Shift+K"))), Ok(()));
        assert_eq!(reg.active.as_deref(), Some("Ctrl+Shift+K"));
    }

    #[test]
    fn invalid_text_during_the_pause_brings_the_previous_back() {
        let mut reg = Fake::default();
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        st.pause(&mut reg);
        st.reject_invalid(&mut reg);
        assert_eq!(reg.active.as_deref(), Some("Ctrl+Alt+N"));
        assert!(!st.paused);
    }

    #[test]
    fn closing_settings_while_recording_registers_again() {
        // A janela de Configurações chama `resume` ao ser destruída.
        let mut reg = Fake::default();
        let mut st = ShortcutState::default();
        st.start(&mut reg, Some(sc("Ctrl+Alt+N")));
        st.pause(&mut reg);
        st.resume(&mut reg);
        assert_eq!(reg.active.as_deref(), Some("Ctrl+Alt+N"));
        // Se outro app pegou a combinação nesse meio-tempo: aviso.
        st.pause(&mut reg);
        reg.taken.push("Ctrl+Alt+N".into());
        st.resume(&mut reg);
        assert!(st.failed);
        assert_eq!(st.registered, None);
    }

    fn prefs(visible: bool, mode: Mode) -> Preferences {
        Preferences {
            visible,
            visibility: Visibility {
                mode,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn action_depends_on_mode_visibility_and_drag() {
        assert_eq!(
            shortcut_action(&prefs(true, Mode::Hover), true, false),
            Action::Ignore
        );
        assert_eq!(
            shortcut_action(&prefs(true, Mode::Hover), false, false),
            Action::Reveal
        );
        assert_eq!(
            shortcut_action(&prefs(false, Mode::Hover), false, false),
            Action::ShowAndReveal
        );
        assert_eq!(
            shortcut_action(&prefs(true, Mode::Always), false, false),
            Action::ToggleVisible
        );
        assert_eq!(
            shortcut_action(&prefs(false, Mode::Always), false, false),
            Action::ToggleVisible
        );
    }

    #[test]
    fn with_an_app_in_fullscreen_the_shortcut_changes_nothing() {
        // Spec 022, FR-005: também com o notch desligado pelo usuário.
        for visible in [true, false] {
            for mode in [Mode::Always, Mode::Hover] {
                let prefs = Preferences {
                    visible,
                    visibility: crate::preferences::Visibility {
                        mode,
                        ..Default::default()
                    },
                    ..Preferences::default()
                };
                assert_eq!(shortcut_action(&prefs, false, true), Action::Ignore);
            }
        }
    }
}
