//! Janela do notch (spec 002).
//!
//! Fase 2 (gate de memória): janela mínima com a stack de produção, tamanho
//! provisório fixo e posição padrão simples. A posição salva, a escala e o
//! tema chegam nas histórias seguintes (specs/002-notch-base/tasks.md).

use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Runtime, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const NOTCH_LABEL: &str = "notch";

/// Tamanho provisório da pílula + margem de 6 px de cada lado (research.md R1).
const PROTOTYPE_WIDTH: f64 = 212.0;
const PROTOTYPE_HEIGHT: f64 = 48.0;
const TOP_GAP: f64 = 8.0;

/// Posição padrão (canto superior esquerdo da janela, em px físicos): centro
/// horizontal da área útil e um pequeno espaço abaixo do topo.
pub fn default_origin(
    work_x: i32,
    work_y: i32,
    work_width: u32,
    window_width_px: f64,
    scale: f64,
) -> (i32, i32) {
    let x = work_x as f64 + (work_width as f64 - window_width_px) / 2.0;
    let y = work_y as f64 + TOP_GAP * scale;
    (x.round() as i32, y.round() as i32)
}

pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, NOTCH_LABEL, WebviewUrl::App("index.html".into()))
        .title("AI Notch")
        .inner_size(PROTOTYPE_WIDTH, PROTOTYPE_HEIGHT)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;

    if let Some(monitor) = window.primary_monitor()? {
        let area = monitor.work_area();
        let scale = monitor.scale_factor();
        let size = LogicalSize::new(PROTOTYPE_WIDTH, PROTOTYPE_HEIGHT).to_physical::<f64>(scale);
        let (x, y) = default_origin(
            area.position.x,
            area.position.y,
            area.size.width,
            size.width,
            scale,
        );
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    window.show()?;
    request_low_memory(&window);
    Ok(())
}

/// Mitigação 1 do gate de memória (research.md R6): pede ao WebView2 o nível
/// de memória baixo, porque o notch passa quase todo o tempo parado. Se o
/// runtime do WebView2 for antigo e não tiver a interface, segue sem o ajuste.
#[cfg(windows)]
fn request_low_memory<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, ICoreWebView2_19,
        };
        use windows_core::Interface;

        // SAFETY: chamadas COM no WebView2 do próprio app, feitas na thread
        // principal pelo `with_webview`, que mantém o controlador vivo.
        unsafe {
            let Ok(core) = webview.controller().CoreWebView2() else {
                return;
            };
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ =
                    core19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
            }
        }
    });
}

#[cfg(not(windows))]
fn request_low_memory<R: Runtime>(_window: &WebviewWindow<R>) {}

/// Mostra a janela do notch, se existir (segunda execução do atalho).
pub fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(NOTCH_LABEL) {
        let _ = window.show();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_origin_centers_horizontally_below_top() {
        assert_eq!(default_origin(0, 0, 1920, 212.0, 1.0), (854, 8));
        // Barra de tarefas no topo: a área útil começa em y = 48.
        assert_eq!(default_origin(0, 48, 1920, 212.0, 1.0), (854, 56));
        // Escala 150%: tamanho e espaço em px físicos.
        assert_eq!(default_origin(0, 0, 2880, 318.0, 1.5), (1281, 12));
        // Monitor secundário à esquerda da tela principal.
        assert_eq!(default_origin(-1920, 0, 1920, 212.0, 1.0), (-1066, 8));
    }
}
