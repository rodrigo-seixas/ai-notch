//! Região da janela do notch (spec 004, research.md R1).
//!
//! Fora da região, a janela não existe para o Windows: não é desenhada e o
//! mouse e os cliques vão para o app de baixo. A conta dos retângulos fica em
//! `placement`; aqui só a chamada ao sistema.

use tauri::{Runtime, WebviewWindow};

use std::sync::OnceLock;

use crate::placement::Region;

/// Ação do atalho de teclado, chamada quando o `WM_HOTKEY` chega ao
/// subclass (spec 004b, research.md R3).
type HotkeyHandler = Box<dyn Fn() + Send + Sync>;
static HOTKEY_HANDLER: OnceLock<HotkeyHandler> = OnceLock::new();

/// Guarda a ação do atalho. Só a primeira chamada vale: a janela do notch
/// existe uma vez por execução.
pub fn set_hotkey_handler(handler: impl Fn() + Send + Sync + 'static) {
    let _ = HOTKEY_HANDLER.set(Box::new(handler));
}

/// Aplica a região; `None` volta à janela inteira (região nula, que acompanha
/// o tamanho da janela sozinha). Falhas são ignoradas: no pior caso o notch
/// fica inteiro, como no modo sempre visível.
#[cfg(windows)]
pub fn apply<R: Runtime>(window: &WebviewWindow<R>, region: Option<Region>) {
    use windows_sys::Win32::Graphics::Gdi::SetWindowRgn;

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = hwnd.0 as windows_sys::Win32::Foundation::HWND;
    keep_frameless(hwnd);
    remove_frame(hwnd);
    // SAFETY: `hwnd` é a janela viva do notch. Depois de `SetWindowRgn`
    // aceitar a região, ela passa a ser do sistema: não chamar `DeleteObject`.
    unsafe {
        let handle = match &region {
            Some(r) => create(r),
            None => std::ptr::null_mut(),
        };
        if region.is_some() && handle.is_null() {
            return;
        }
        let region = handle;
        SetWindowRgn(hwnd, region, 1);
    }
}

/// Cria a região GDI. Na união (spec 010), cada parte é somada com
/// `CombineRgn(RGN_OR)` e apagada depois; se uma falhar, devolve nula.
#[cfg(windows)]
unsafe fn create(region: &Region) -> windows_sys::Win32::Graphics::Gdi::HRGN {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        CombineRgn, CreatePolygonRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, ERROR,
        RGN_OR, WINDING,
    };
    // SAFETY: só cria e combina regiões novas, que este código possui.
    unsafe {
        match region {
            Region::Rect(r) => CreateRectRgn(r.x, r.y, r.x + r.width, r.y + r.height),
            // Somar 1: diferente do `CreateRectRgn`, o canto de baixo e o da
            // direita do retângulo arredondado ficam de fora da região.
            Region::RoundRect { rect: r, diameter } => CreateRoundRectRgn(
                r.x,
                r.y,
                r.x + r.width + 1,
                r.y + r.height + 1,
                *diameter,
                *diameter,
            ),
            Region::Polygon(points) => {
                let points: Vec<POINT> = points.iter().map(|&(x, y)| POINT { x, y }).collect();
                CreatePolygonRgn(points.as_ptr(), points.len() as i32, WINDING)
            }
            Region::Union(parts) => {
                let total = CreateRectRgn(0, 0, 0, 0);
                if total.is_null() {
                    return total;
                }
                for part in parts {
                    let one = create(part);
                    if one.is_null() {
                        DeleteObject(total);
                        return std::ptr::null_mut();
                    }
                    let result = CombineRgn(total, total, one, RGN_OR);
                    DeleteObject(one);
                    if result == ERROR {
                        DeleteObject(total);
                        return std::ptr::null_mut();
                    }
                }
                total
            }
        }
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
        SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos,
    };
    let frame = FRAME_STYLES as isize;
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

/// Bits de estilo da moldura que a janela do notch nunca deve ter.
#[cfg(windows)]
const FRAME_STYLES: u32 = {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME,
    };
    WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX
};

/// Identificador do nosso subclass na janela do notch.
#[cfg(windows)]
const SUBCLASS_ID: usize = 0x414E_4F54; // "ANOT"

/// Impede a moldura de voltar entre um `apply` e outro (v0.6.0: a barra de
/// título "AI Notch" reapareceu no topo do traço e acima do card na base).
/// O tao reaplica os estilos da janela em vários momentos, não só ao mostrar;
/// em vez de correr atrás de cada um, a janela recusa os bits de moldura
/// (`WM_STYLECHANGING`) e não pinta área de moldura (`WM_NCPAINT`,
/// `WM_NCACTIVATE`). `SetWindowSubclass` com o mesmo id e a mesma função não
/// instala de novo, então pode rodar a cada `apply`.
#[cfg(windows)]
fn keep_frameless(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::Shell::SetWindowSubclass;
    // SAFETY: `hwnd` é a janela viva do notch, na thread dela (os comandos
    // que chegam aqui rodam na thread principal do Tauri). O subclass sai
    // sozinho quando a janela é destruída.
    unsafe {
        SetWindowSubclass(hwnd, Some(frameless_proc), SUBCLASS_ID, 0);
    }
}

#[cfg(windows)]
unsafe extern "system" fn frameless_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::Shell::DefSubclassProc;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, STYLESTRUCT, WM_HOTKEY, WM_NCACTIVATE, WM_NCPAINT, WM_STYLECHANGING,
    };
    // SAFETY: chamado pelo Windows com mensagens desta janela; em
    // `WM_STYLECHANGING`, `lparam` aponta para um `STYLESTRUCT` gravável.
    unsafe {
        match msg {
            WM_STYLECHANGING if wparam as i32 == GWL_STYLE => {
                let change = &mut *(lparam as *mut STYLESTRUCT);
                change.styleNew &= !FRAME_STYLES;
            }
            // Sem moldura não há o que pintar fora da área do webview.
            WM_NCPAINT => return 0,
            // `lparam = -1`: ativa e desativa sem redesenhar a barra de título.
            WM_NCACTIVATE => return DefSubclassProc(hwnd, msg, wparam, -1),
            // O atalho de teclado: só agenda a ação e responde na hora.
            WM_HOTKEY if wparam as i32 == crate::shortcut::HOTKEY_ID => {
                if let Some(handler) = HOTKEY_HANDLER.get() {
                    handler();
                }
                return 0;
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

#[cfg(not(windows))]
pub fn apply<R: Runtime>(_window: &WebviewWindow<R>, _region: Option<Region>) {}
