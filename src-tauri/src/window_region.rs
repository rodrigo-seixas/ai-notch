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
    remove_frame(hwnd);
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

/// Tira da janela os estilos de moldura (barra de título, borda de
/// redimensionar, botões). O tao mantém esses estilos numa janela sem
/// decoração e só esconde a moldura; com uma região aplicada, o Windows volta
/// a desenhá-la (a "borda grande" que aparecia na base, v0.5.1) e, no arraste,
/// puxa a janela para a barra de título ficar na tela. O tao reaplica os
/// estilos ao mostrar a janela, por isso isto roda a cada `apply`.
#[cfg(windows)]
fn remove_frame(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
        WS_SYSMENU, WS_THICKFRAME,
    };
    let frame =
        (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX) as isize;
    // SAFETY: `hwnd` é a janela viva do notch; só lê e troca bits de estilo.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        if style & frame != 0 {
            SetWindowLongPtrW(hwnd, GWL_STYLE, style & !frame);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn apply<R: Runtime>(_window: &WebviewWindow<R>, _rect: Option<RegionRect>) {}
