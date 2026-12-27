//! Janela do notch (spec 002).
//!
//! O tamanho da janela vem do tema e da escala (`placement::layout`). A
//! posição salva e a escala pelo menu chegam nas histórias seguintes
//! (specs/002-notch-base/tasks.md).

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Runtime, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::placement::{self, Pill, WindowSize};
use crate::preferences;
use crate::theme::{self, LoadedTheme, Theme, ThemeWarning};

pub const NOTCH_LABEL: &str = "notch";
const TOP_GAP: f64 = 8.0;
const THEMES_DIR: &str = "themes";

/// Estado do notch em execução, compartilhado entre a janela e o menu.
pub struct NotchRuntime {
    pub loaded: LoadedTheme,
    pub scale: f64,
}

impl NotchRuntime {
    pub fn warnings(&self) -> Vec<ThemeWarning> {
        self.loaded.warnings.clone()
    }

    pub fn state(&self) -> NotchState {
        let layout = placement::layout(&self.loaded.theme, self.scale);
        NotchState {
            theme: self.loaded.theme.clone(),
            scale: self.scale,
            window_size: layout.window_size,
            pill: layout.pill,
            margin: layout.margin,
        }
    }
}

/// Carga de `get_notch_state` e de `notch://state-changed` (contracts/ipc.md).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotchState {
    pub theme: Theme,
    pub scale: f64,
    pub window_size: WindowSize,
    pub pill: Pill,
    pub margin: f64,
}

#[tauri::command]
pub fn get_notch_state(runtime: State<'_, Mutex<NotchRuntime>>) -> NotchState {
    runtime.lock().unwrap().state()
}

/// Lê preferências e tema da pasta de configuração do app
/// (`%APPDATA%\com.rodrigoseixas.ainotch`). Só leitura.
pub fn load_runtime<R: Runtime>(app: &AppHandle<R>) -> NotchRuntime {
    match app.path().app_config_dir() {
        Ok(dir) => {
            let prefs = preferences::load(&dir);
            NotchRuntime {
                loaded: theme::load_active(&prefs.active_theme, &dir.join(THEMES_DIR)),
                scale: prefs.clamped_scale(),
            }
        }
        Err(_) => NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![],
            },
            scale: 1.0,
        },
    }
}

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

pub fn create<R: Runtime>(app: &AppHandle<R>, state: &NotchState) -> tauri::Result<()> {
    let size = state.window_size;
    let window = WebviewWindowBuilder::new(app, NOTCH_LABEL, WebviewUrl::App("index.html".into()))
        .title("AI Notch")
        .inner_size(size.width, size.height)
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
        let physical = LogicalSize::new(size.width, size.height).to_physical::<f64>(scale);
        let (x, y) = default_origin(
            area.position.x,
            area.position.y,
            area.size.width,
            physical.width,
            scale,
        );
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    window.show()?;
    request_low_memory(&window);
    Ok(())
}

/// Mostra a janela do notch, se existir (segunda execução do atalho).
pub fn show<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(NOTCH_LABEL) {
        let _ = window.show();
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_carries_theme_scale_and_layout() {
        let runtime = NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![ThemeWarning::LowContrast],
            },
            scale: 1.5,
        };
        let state = runtime.state();
        assert_eq!(state.scale, 1.5);
        assert_eq!(state.pill.width, 300.0);
        assert_eq!(state.window_size.width, 300.0 + 2.0 * state.margin);
        assert_eq!(runtime.warnings(), vec![ThemeWarning::LowContrast]);
        // Nomes dos campos que o frontend lê (contracts/ipc.md).
        let json = serde_json::to_value(&state).unwrap();
        for key in ["theme", "scale", "windowSize", "pill", "margin"] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert_eq!(json["theme"]["showIcon"], true);
        assert_eq!(json["theme"]["cornerRadius"], 18.0);
    }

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
