//! Iniciar com o Windows (spec 002, história 5; research.md R5).
//!
//! O registro fica com o `tauri-plugin-autostart`, que grava em
//! `HKCU\...\Run` com o nome do app ("AI Notch") e respeita a marca de
//! desativado das Configurações do Windows (`StartupApproved\Run`): ao ligar,
//! limpa a marca; ao consultar, considera desligado se a marca existir. O
//! desinstalador do Tauri apaga essa mesma entrada, exceto numa atualização.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;

use crate::notch_window::NotchRuntime;
use crate::preferences::Preferences;

/// Regra da primeira execução (FR-019, FR-020): só liga o início automático
/// uma vez. Depois, nem uma atualização religa o que o usuário desligou.
pub fn should_enable_on_start(prefs: &Preferences) -> bool {
    !prefs.autostart_initialized
}

/// Na abertura: liga na primeira execução e marca que já ligou.
/// Em `npm run tauri dev` não liga: registraria o executável de debug e
/// marcaria a primeira execução na mesma pasta do app instalado.
pub fn apply_first_run<R: Runtime>(app: &AppHandle<R>) {
    if cfg!(debug_assertions) {
        return;
    }
    let Some(runtime) = app.try_state::<Mutex<NotchRuntime>>() else {
        return;
    };
    let mut runtime = runtime.lock().unwrap();
    if !should_enable_on_start(&runtime.prefs) {
        return;
    }
    if let Err(error) = app.autolaunch().enable() {
        eprintln!("AI Notch: não foi possível ligar o início automático ({error})");
        return;
    }
    let prefs = Preferences {
        autostart_initialized: true,
        ..runtime.prefs.clone()
    };
    runtime.update_prefs(prefs);
}

/// Estado real, para a caixa da tela de Configurações.
pub fn is_enabled<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Caixa "Iniciar com o Windows" das Configurações: alterna.
pub fn toggle<R: Runtime>(app: &AppHandle<R>) {
    let manager = app.autolaunch();
    let result = if manager.is_enabled().unwrap_or(false) {
        manager.disable()
    } else {
        manager.enable()
    };
    if let Err(error) = result {
        eprintln!("AI Notch: não foi possível mudar o início automático ({error})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_enables_once() {
        let fresh = Preferences::default();
        assert!(should_enable_on_start(&fresh));
        let done = Preferences {
            autostart_initialized: true,
            ..Default::default()
        };
        assert!(!should_enable_on_start(&done));
    }

    #[test]
    fn update_does_not_turn_it_back_on() {
        // Usuário desligou depois da primeira execução; a atualização mantém
        // as preferências e, com a marca ligada, nada é religado.
        let after_update = Preferences {
            autostart_initialized: true,
            ..Default::default()
        };
        assert!(!should_enable_on_start(&after_update));
    }
}
