//! Tela de Configurações (spec 002, FR-021, FR-022, FR-024).
//!
//! Contrato: `specs/002-notch-base/contracts/settings.md`. A janela é criada
//! ao abrir e destruída ao fechar, para não pesar na memória do notch parado.
//! O estado mostrado é montado por uma função pura (`build_view`), testada.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

use crate::autostart;
use crate::notch_window::{self, NotchRuntime};
use crate::placement;
use crate::preferences::{Edge, MAX_SCALE, MIN_SCALE, Mode};
use crate::provider::ProviderSnapshot;
use crate::providers;
use crate::theme::ThemeWarning;
use crate::update::{self, UpdateMenuItem, UpdateRuntime};

pub const SETTINGS_LABEL: &str = "settings";
pub const SETTINGS_CHANGED_EVENT: &str = "settings://changed";

/// Botão de atualização na tela (o antigo item do menu).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateView {
    pub label: String,
    pub enabled: bool,
}

/// Tudo o que a tela mostra (contracts/settings.md, `get_settings`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub version: String,
    pub visible: bool,
    pub scale_percent: u32,
    pub can_grow: bool,
    pub can_shrink: bool,
    pub is_default_size: bool,
    pub autostart: bool,
    pub warnings: Vec<String>,
    pub update: Option<UpdateView>,
    /// Estado de cada provedor, na ordem Claude e Codex, para as linhas da
    /// tela (spec 003, FR-017; spec 005, FR-016).
    pub providers: Vec<ProviderSnapshot>,
    /// Seção "Aparência" (spec 004, contracts/appearance-ipc.md).
    pub appearance: AppearanceView,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct AppearanceView {
    pub mode: Mode,
    pub edge: Edge,
}

/// Texto dos avisos de tema, agora na tela (antes itens 2a e 2b do menu).
pub fn warning_texts(warnings: &[ThemeWarning]) -> Vec<String> {
    warnings
        .iter()
        .map(|w| match w {
            ThemeWarning::ThemeInvalid(error) => {
                format!("Tema com erro ({error}): usando o padrão.")
            }
            ThemeWarning::LowContrast => {
                "Tema com contraste baixo: o texto pode ficar ilegível.".to_string()
            }
        })
        .collect()
}

pub fn build_view(
    version: &str,
    visible: bool,
    scale: f64,
    autostart: bool,
    warnings: &[ThemeWarning],
    update: Option<UpdateMenuItem>,
) -> SettingsView {
    let scale = placement::clamp_scale(scale);
    SettingsView {
        version: version.to_string(),
        visible,
        scale_percent: (scale * 100.0).round() as u32,
        can_grow: scale < MAX_SCALE,
        can_shrink: scale > MIN_SCALE,
        is_default_size: (scale - 1.0).abs() < 1e-9,
        autostart,
        warnings: warning_texts(warnings),
        update: update.map(|u| UpdateView {
            label: u.label,
            enabled: u.enabled,
        }),
        providers: Vec::new(),
        appearance: AppearanceView::default(),
    }
}

fn current_view<R: Runtime>(app: &AppHandle<R>) -> SettingsView {
    let warnings = app
        .try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().warnings())
        .unwrap_or_default();
    let update = app
        .try_state::<UpdateRuntime>()
        .and_then(|rt| rt.machine.lock().unwrap().menu_item());
    let mut view = build_view(
        &app.package_info().version.to_string(),
        notch_window::is_visible(app),
        notch_window::current_scale(app),
        autostart::is_enabled(app),
        &warnings,
        update,
    );
    view.providers = providers::current_snapshots(app);
    if let Some(rt) = app.try_state::<Mutex<NotchRuntime>>() {
        let v = rt.lock().unwrap().prefs.visibility;
        view.appearance = AppearanceView {
            mode: v.mode,
            edge: v.edge,
        };
    }
    view
}

/// Avisa a tela (se estiver aberta) que algo mudou.
pub fn notify_changed<R: Runtime>(app: &AppHandle<R>) {
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        let _ = app.emit_to(SETTINGS_LABEL, SETTINGS_CHANGED_EVENT, current_view(app));
    }
}

/// Item "Configurações" do menu: abre a janela ou traz a existente para frente.
/// A criação roda numa tarefa à parte: criar um WebView2 de dentro do handler
/// do menu pode travar no Windows.
pub fn open<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { create(&app) });
}

fn create<R: Runtime>(app: &AppHandle<R>) {
    // Dois cliques rápidos podem chegar aqui juntos.
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        return;
    }
    let built =
        WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Configurações do AI Notch")
            .inner_size(420.0, 520.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .center()
            .focused(true)
            .build();
    if let Err(error) = built {
        eprintln!("AI Notch: não foi possível abrir as Configurações ({error})");
    }
}

#[tauri::command]
pub fn get_settings<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    current_view(&app)
}

#[tauri::command]
pub fn set_notch_visible<R: Runtime>(app: AppHandle<R>, visible: bool) -> SettingsView {
    if notch_window::is_visible(&app) != visible {
        notch_window::toggle_visibility(&app);
    }
    current_view(&app)
}

/// `steps`: +1 aumenta, -1 diminui, 0 volta ao tamanho padrão (passos de 10%).
#[tauri::command]
pub fn change_size<R: Runtime>(app: AppHandle<R>, steps: i32) -> SettingsView {
    let scale = if steps == 0 {
        1.0
    } else {
        placement::step_scale(notch_window::current_scale(&app), steps)
    };
    notch_window::apply_scale(&app, scale, true);
    current_view(&app)
}

#[tauri::command]
pub fn set_autostart<R: Runtime>(app: AppHandle<R>, enabled: bool) -> SettingsView {
    if autostart::is_enabled(&app) != enabled {
        autostart::toggle(&app);
    }
    current_view(&app)
}

/// Modo "Sempre visível" ou "Escondido, aparece ao passar o mouse" (FR-001).
#[tauri::command]
pub fn set_visibility_mode<R: Runtime>(app: AppHandle<R>, mode: Mode) -> SettingsView {
    notch_window::set_visibility_mode(&app, mode);
    current_view(&app)
}

#[tauri::command]
pub fn install_update<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    update::start_install(&app);
    current_view(&app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeError;

    #[test]
    fn view_reflects_size_limits_and_percent() {
        let v = build_view("0.2.0", true, 1.0, true, &[], None);
        assert_eq!(v.scale_percent, 100);
        assert!(v.can_grow && v.can_shrink && v.is_default_size);
        let max = build_view("0.2.0", true, 2.0, true, &[], None);
        assert!(!max.can_grow && max.can_shrink && !max.is_default_size);
        let min = build_view("0.2.0", true, 0.5, true, &[], None);
        assert!(min.can_grow && !min.can_shrink);
        assert_eq!(
            build_view("0.2.0", true, 1.3, true, &[], None).scale_percent,
            130
        );
    }

    #[test]
    fn theme_warnings_become_readable_texts() {
        let texts = warning_texts(&[
            ThemeWarning::ThemeInvalid(ThemeError::NotFound),
            ThemeWarning::LowContrast,
        ]);
        assert_eq!(
            texts,
            vec![
                "Tema com erro (arquivo não encontrado): usando o padrão.".to_string(),
                "Tema com contraste baixo: o texto pode ficar ilegível.".to_string(),
            ]
        );
    }

    #[test]
    fn update_button_comes_from_the_update_state() {
        let v = build_view(
            "0.2.0",
            false,
            1.0,
            false,
            &[],
            Some(UpdateMenuItem {
                label: "Atualizar para v0.2.1".into(),
                enabled: true,
            }),
        );
        assert_eq!(
            v.update,
            Some(UpdateView {
                label: "Atualizar para v0.2.1".into(),
                enabled: true
            })
        );
        assert!(!v.visible && !v.autostart);
    }

    #[test]
    fn view_uses_the_field_names_of_the_contract() {
        let json = serde_json::to_value(build_view("0.2.0", true, 1.0, true, &[], None)).unwrap();
        for key in [
            "version",
            "visible",
            "scalePercent",
            "canGrow",
            "canShrink",
            "isDefaultSize",
            "autostart",
            "warnings",
            "update",
            "appearance",
        ] {
            assert!(json.get(key).is_some(), "falta {key}");
        }
        assert_eq!(json["appearance"]["mode"], "always");
        assert_eq!(json["appearance"]["edge"], "free");
    }

    #[test]
    fn visibility_mode_is_read_from_the_contract_names() {
        assert_eq!(
            serde_json::from_str::<Mode>("\"hover\"").unwrap(),
            Mode::Hover
        );
        assert_eq!(
            serde_json::from_str::<Mode>("\"always\"").unwrap(),
            Mode::Always
        );
        assert!(serde_json::from_str::<Mode>("\"zoom\"").is_err());
    }
}
