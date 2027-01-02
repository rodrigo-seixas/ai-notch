//! Esconder o notch com um app em tela cheia (spec 022).
//!
//! Uma vez por segundo, o app pergunta ao Windows qual janela está em uso e se
//! ela cobre o monitor do notch inteiro. Só lê posição, estilo e classe da
//! janela: nunca o título nem o conteúdo, e nada vai para log.

use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager, Runtime};

use crate::notch_window::{self, NOTCH_LABEL, NotchRuntime};

const TICK: Duration = Duration::from_secs(1);

/// Identificador de uma janela do sistema.
pub type WindowId = isize;

/// O que se sabe de uma janela em relação ao monitor do notch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// Está no monitor do notch.
    pub here: bool,
    /// Cobre esse monitor inteiro, barra de tarefas incluída.
    pub covers: bool,
    /// Maximizada com barra de título: cobre a tela num monitor sem barra de
    /// tarefas, mas não é tela cheia.
    pub maximized: bool,
    /// Área de trabalho, barra de tarefas ou outra janela do próprio Windows.
    pub shell: bool,
    /// Do próprio AI Notch.
    pub own: bool,
    /// Visível, não minimizada e não escondida pelo sistema.
    pub visible: bool,
}

impl Seen {
    pub fn is_fullscreen(&self) -> bool {
        self.here && self.covers && self.visible && !self.maximized && !self.shell && !self.own
    }
}

/// Janela em tela cheia que esconde o notch agora, se houver. `previous` é a
/// da última volta. Com dois monitores, usar o outro não tira o filme da tela
/// cheia: a anterior continua valendo enquanto ainda cobrir o monitor do
/// notch e a janela em uso estiver em outro.
pub fn decide(
    previous: Option<(WindowId, Seen)>,
    front: Option<(WindowId, Seen)>,
) -> Option<WindowId> {
    if let Some((id, seen)) = front {
        if seen.is_fullscreen() {
            return Some(id);
        }
        if seen.here {
            return None;
        }
    }
    previous
        .filter(|(_, seen)| seen.is_fullscreen())
        .map(|(id, _)| id)
}

/// Confere a cada segundo e avisa o notch quando muda. Com a opção desligada
/// ou o notch escondido pelo usuário, não consulta nada.
pub fn spawn_loop<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let mut hiding: Option<WindowId> = None;
        loop {
            tokio::time::sleep(TICK).await;
            let active = app.try_state::<Mutex<NotchRuntime>>().is_some_and(|rt| {
                let rt = rt.lock().unwrap();
                rt.prefs.visible && rt.prefs.hide_in_fullscreen_enabled()
            });
            let next = if active { look(&app, hiding) } else { None };
            if next.is_some() != hiding.is_some() {
                let handle = app.clone();
                let fullscreen = next.is_some();
                let _ = app.run_on_main_thread(move || {
                    notch_window::set_fullscreen(&handle, fullscreen);
                });
            }
            hiding = next;
        }
    });
}

/// A mesma pergunta do laço, na hora.
pub fn is_covering_now<R: Runtime>(app: &AppHandle<R>) -> bool {
    look(app, None).is_some()
}

#[cfg(windows)]
fn look<R: Runtime>(app: &AppHandle<R>, previous: Option<WindowId>) -> Option<WindowId> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    let notch = app.get_webview_window(NOTCH_LABEL)?.hwnd().ok()?.0 as HWND;
    // SAFETY: função sem ponteiros.
    let front = unsafe { GetForegroundWindow() };
    let with_state = |id: WindowId| windows::see(id as HWND, notch).map(|seen| (id, seen));
    decide(
        previous.and_then(with_state),
        (!front.is_null())
            .then_some(front as WindowId)
            .and_then(with_state),
    )
}

#[cfg(not(windows))]
fn look<R: Runtime>(app: &AppHandle<R>, _previous: Option<WindowId>) -> Option<WindowId> {
    // Alvo só Windows: aqui só para compilar e testar a decisão.
    let _ = app.get_webview_window(NOTCH_LABEL);
    decide(None, None)
}

#[cfg(windows)]
mod windows {
    use super::Seen;
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetClassNameW, GetShellWindow, GetWindowLongPtrW, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, WS_CAPTION,
    };

    /// Janelas do próprio Windows que cobrem a tela sem ser um app em tela
    /// cheia: área de trabalho, Alt+Tab, Iniciar e central de ações.
    const SHELL_CLASSES: [&str; 6] = [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "XamlExplorerHostIslandWindow",
        "Windows.UI.Core.CoreWindow",
    ];

    pub fn see(hwnd: HWND, notch: HWND) -> Option<Seen> {
        // SAFETY: todas as funções aceitam uma janela que já fechou (devolvem
        // erro); os ponteiros são de variáveis locais do tamanho pedido.
        unsafe {
            if IsWindow(hwnd) == 0 {
                return None;
            }
            let monitor = MonitorFromWindow(notch, MONITOR_DEFAULTTONEAREST);
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            let mut r: RECT = std::mem::zeroed();
            if GetMonitorInfoW(monitor, &mut info) == 0 || GetWindowRect(hwnd, &mut r) == 0 {
                return None;
            }
            let m = info.rcMonitor;
            let mut name = [0u16; 64];
            let len = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
            let class = String::from_utf16_lossy(&name[..len]);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let mut cloaked = 0u32;
            // Falha (janela sem o atributo) deixa `cloaked` em 0: não escondida.
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED as u32,
                (&raw mut cloaked).cast(),
                size_of::<u32>() as u32,
            );
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            Some(Seen {
                here: MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) == monitor,
                covers: r.left <= m.left
                    && r.top <= m.top
                    && r.right >= m.right
                    && r.bottom >= m.bottom,
                maximized: IsZoomed(hwnd) != 0 && style & WS_CAPTION == WS_CAPTION,
                shell: hwnd == GetShellWindow() || SHELL_CLASSES.contains(&class.as_str()),
                own: pid == std::process::id(),
                visible: IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 && cloaked == 0,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: Seen = Seen {
        here: true,
        covers: true,
        maximized: false,
        shell: false,
        own: false,
        visible: true,
    };

    #[test]
    fn only_an_app_covering_the_notch_monitor_counts() {
        assert_eq!(decide(None, Some((7, GAME))), Some(7));
        for other in [
            Seen {
                here: false,
                ..GAME
            },
            Seen {
                covers: false,
                ..GAME
            },
            // Maximizada num monitor sem barra de tarefas.
            Seen {
                maximized: true,
                ..GAME
            },
            // Área de trabalho com "Mostrar área de trabalho".
            Seen {
                shell: true,
                ..GAME
            },
            Seen { own: true, ..GAME },
            Seen {
                visible: false,
                ..GAME
            },
        ] {
            assert_eq!(decide(None, Some((7, other))), None, "{other:?}");
        }
        assert_eq!(decide(None, None), None);
    }

    #[test]
    fn the_movie_keeps_hiding_while_the_other_monitor_is_in_use() {
        let editor = Seen {
            here: false,
            covers: false,
            ..GAME
        };
        assert_eq!(decide(Some((7, GAME)), Some((8, editor))), Some(7));
        // Troca de foco sem janela em uso: nada pisca.
        assert_eq!(decide(Some((7, GAME)), None), Some(7));
        // O filme saiu da tela cheia, foi minimizado ou fechou.
        let windowed = Seen {
            covers: false,
            ..GAME
        };
        let minimized = Seen {
            visible: false,
            ..GAME
        };
        assert_eq!(decide(Some((7, windowed)), Some((8, editor))), None);
        assert_eq!(decide(Some((7, minimized)), Some((8, editor))), None);
        assert_eq!(decide(None, Some((8, editor))), None);
    }

    #[test]
    fn another_window_on_top_in_the_same_monitor_brings_the_notch_back() {
        let chat = Seen {
            covers: false,
            ..GAME
        };
        assert_eq!(decide(Some((7, GAME)), Some((8, chat))), None);
        // De um app em tela cheia para outro: continua escondido.
        assert_eq!(decide(Some((7, GAME)), Some((9, GAME))), Some(9));
    }
}
