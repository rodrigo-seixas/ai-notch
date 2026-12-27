//! Janela do notch (spec 002).
//!
//! O tamanho da janela vem do tema e da escala (`placement::layout`); a
//! visibilidade e o tema ativo vêm das preferências. A posição salva e a
//! escala pelo menu chegam nas histórias seguintes (tasks.md).

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Runtime, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::placement::{self, Pill, WindowSize};
use crate::preferences::{self, Preferences};
use crate::theme::{self, LoadedTheme, Theme, ThemeWarning};
use crate::tray;

pub const NOTCH_LABEL: &str = "notch";
const THEMES_DIR: &str = "themes";

/// Estado do notch em execução, compartilhado entre a janela e o menu.
pub struct NotchRuntime {
    pub loaded: LoadedTheme,
    pub prefs: Preferences,
    /// Pasta de configuração (`%APPDATA%\com.rodrigoseixas.ainotch`). Sem ela,
    /// o app funciona, mas não salva preferências.
    pub config_dir: Option<PathBuf>,
}

impl NotchRuntime {
    pub fn warnings(&self) -> Vec<ThemeWarning> {
        self.loaded.warnings.clone()
    }

    pub fn scale(&self) -> f64 {
        self.prefs.clamped_scale()
    }

    pub fn state(&self) -> NotchState {
        let scale = self.scale();
        let layout = placement::layout(&self.loaded.theme, scale);
        NotchState {
            theme: self.loaded.theme.clone(),
            scale,
            window_size: layout.window_size,
            pill: layout.pill,
            margin: layout.margin,
        }
    }

    /// Troca as preferências e salva. Uma falha ao salvar não impede o app de
    /// seguir; a escolha só não é lembrada na próxima abertura.
    fn update_prefs(&mut self, prefs: Preferences) {
        if prefs == self.prefs {
            return;
        }
        self.prefs = prefs;
        if let Some(dir) = &self.config_dir
            && let Err(error) = preferences::save(dir, &self.prefs)
        {
            eprintln!("AI Notch: não foi possível salvar as preferências ({error})");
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

/// Lê preferências e tema da pasta de configuração do app. Preferências
/// corrompidas viram o padrão e são regravadas; a pasta de temas só é lida.
pub fn load_runtime<R: Runtime>(app: &AppHandle<R>) -> NotchRuntime {
    let config_dir = app.path().app_config_dir().ok();
    let prefs = config_dir
        .as_deref()
        .map(preferences::load_or_repair)
        .unwrap_or_default();
    let loaded = match &config_dir {
        Some(dir) => theme::load_active(&prefs.active_theme, &dir.join(THEMES_DIR)),
        None => LoadedTheme {
            theme: theme::default_theme(),
            warnings: vec![],
        },
    };
    NotchRuntime {
        loaded,
        prefs,
        config_dir,
    }
}

/// Cria a janela na posição padrão e a mostra se a preferência `visible`
/// estiver ligada (FR-001, FR-004).
pub fn create<R: Runtime>(
    app: &AppHandle<R>,
    state: &NotchState,
    visible: bool,
) -> tauri::Result<()> {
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
        let (x, y) = placement::default_window_origin(
            area.position.x,
            area.position.y,
            area.size.width,
            physical.width,
            state.margin,
            scale,
        );
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    request_low_memory(&window);
    if visible {
        window.show()?;
    } else {
        suspend(&window);
    }
    Ok(())
}

fn apply_visibility<R: Runtime>(app: &AppHandle<R>, visible: bool) {
    let Some(window) = app.get_webview_window(NOTCH_LABEL) else {
        return;
    };
    if visible {
        resume(&window);
        // A janela não é focável: mostrar não tira o foco do app em uso.
        let _ = window.show();
    } else {
        let _ = window.hide();
        suspend(&window);
    }
}

/// Item "Esconder notch"/"Mostrar notch" do menu: alterna e salva (FR-004).
pub fn toggle_visibility<R: Runtime>(app: &AppHandle<R>) {
    let visible = {
        let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
            return;
        };
        let mut runtime = runtime.lock().unwrap();
        let prefs = Preferences {
            visible: !runtime.prefs.visible,
            ..runtime.prefs.clone()
        };
        runtime.update_prefs(prefs);
        runtime.prefs.visible
    };
    apply_visibility(app, visible);
    tray::refresh(app);
}

/// Segunda execução do atalho: mostra o notch e salva (FR-005).
pub fn on_second_instance<R: Runtime>(app: &AppHandle<R>) {
    if let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() {
        let mut runtime = runtime.lock().unwrap();
        let prefs = preferences::on_second_instance(runtime.prefs.clone());
        runtime.update_prefs(prefs);
    }
    apply_visibility(app, true);
    tray::refresh(app);
}

/// Visibilidade atual, para o texto do item do menu.
pub fn is_visible<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().prefs.visible)
        .unwrap_or(true)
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

/// Com o notch escondido, suspende o WebView2 para liberar memória e CPU
/// (research.md R6, mitigação 1). O WebView só aceita suspender quando o
/// controlador está invisível; qualquer falha é ignorada.
#[cfg(windows)]
fn suspend<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use webview2_com::TrySuspendCompletedHandler;
        use windows_core::Interface;

        // SAFETY: mesmas condições de `request_low_memory`.
        unsafe {
            let controller = webview.controller();
            let _ = controller.SetIsVisible(false);
            let Ok(core) = controller.CoreWebView2() else {
                return;
            };
            if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                let handler = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
                let _ = core3.TrySuspend(&handler);
            }
        }
    });
}

/// Desfaz `suspend` antes de mostrar o notch.
#[cfg(windows)]
fn resume<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.with_webview(|webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use windows_core::Interface;

        // SAFETY: mesmas condições de `request_low_memory`.
        unsafe {
            let controller = webview.controller();
            if let Ok(core) = controller.CoreWebView2()
                && let Ok(core3) = core.cast::<ICoreWebView2_3>()
            {
                let _ = core3.Resume();
            }
            let _ = controller.SetIsVisible(true);
        }
    });
}

#[cfg(not(windows))]
fn suspend<R: Runtime>(_window: &WebviewWindow<R>) {}

#[cfg(not(windows))]
fn resume<R: Runtime>(_window: &WebviewWindow<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_prefs_saves_only_when_something_changed() {
        let dir = std::env::temp_dir().join(format!("ainotch-runtime-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut runtime = NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![],
            },
            prefs: Preferences::default(),
            config_dir: Some(dir.clone()),
        };
        runtime.update_prefs(Preferences::default());
        assert!(!dir.join(preferences::FILE_NAME).exists());
        let hidden = Preferences {
            visible: false,
            ..Default::default()
        };
        runtime.update_prefs(hidden.clone());
        assert_eq!(preferences::load(&dir), hidden);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn state_carries_theme_scale_and_layout() {
        let runtime = NotchRuntime {
            loaded: LoadedTheme {
                theme: theme::default_theme(),
                warnings: vec![ThemeWarning::LowContrast],
            },
            prefs: Preferences {
                scale: 1.5,
                ..Default::default()
            },
            config_dir: None,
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
}
