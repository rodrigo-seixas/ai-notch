//! Região da janela do notch (spec 004, research.md R1).
//!
//! Fora da região, a janela não existe para o Windows: não é desenhada e o
//! mouse e os cliques vão para o app de baixo. A conta dos retângulos fica em
//! `placement`; aqui só a chamada ao sistema.

use tauri::{Runtime, WebviewWindow};

use crate::placement::RegionRect;

/// Aplica a região; `None` volta à janela inteira (região nula, que acompanha
/// o tamanho da janela sozinha). Falhas são ignoradas: no pior caso o notch
/// fica inteiro, como no modo sempre visível.
#[cfg(windows)]
pub fn apply<R: Runtime>(window: &WebviewWindow<R>, rect: Option<RegionRect>) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = hwnd.0 as windows_sys::Win32::Foundation::HWND;
    // SAFETY: `hwnd` é a janela viva do notch. Depois de `SetWindowRgn`
    // aceitar a região, ela passa a ser do sistema: não chamar `DeleteObject`.
    unsafe {
        let region = match rect {
            Some(r) => {
                let handle = CreateRectRgn(r.x, r.y, r.x + r.width, r.y + r.height);
                if handle.is_null() {
                    return;
                }
                handle
            }
            None => std::ptr::null_mut(),
        };
        SetWindowRgn(hwnd, region, 1);
    }
}

#[cfg(not(windows))]
pub fn apply<R: Runtime>(_window: &WebviewWindow<R>, _rect: Option<RegionRect>) {}
