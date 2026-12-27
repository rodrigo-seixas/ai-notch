//! Ícone e menu da bandeja do sistema.
//!
//! Contratos: `specs/001-installable-skeleton/contracts/tray-menu.md`, trocado
//! por `specs/002-notch-base/contracts/tray-menu.md` (FR-021): o menu tem só a
//! versão, "Configurações" e "Sair". O resto mora na tela de Configurações.
//! A estrutura do menu é uma função pura (testada abaixo); `create` só traduz
//! esse modelo para a API de bandeja do Tauri.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Runtime};

use crate::settings_window;

pub const TRAY_ID: &str = "main";
pub const VERSION_ITEM_ID: &str = "version";
pub const SETTINGS_ITEM_ID: &str = "settings";
pub const QUIT_ITEM_ID: &str = "quit";

/// Texto exibido ao passar o mouse no ícone (FR-005).
pub fn tooltip(version: &str) -> String {
    format!("AI Notch v{version}")
}

/// Uma entrada do menu da bandeja, independente do Tauri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    Item {
        id: &'static str,
        label: String,
        enabled: bool,
    },
    Separator,
}

/// Menu da bandeja: versão (informativa), "Configurações", separador e "Sair".
pub fn menu_entries(version: &str) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item {
            id: VERSION_ITEM_ID,
            label: tooltip(version),
            enabled: false,
        },
        MenuEntry::Item {
            id: SETTINGS_ITEM_ID,
            label: "Configurações".to_string(),
            enabled: true,
        },
        MenuEntry::Separator,
        MenuEntry::Item {
            id: QUIT_ITEM_ID,
            label: "Sair".to_string(),
            enabled: true,
        },
    ]
}

fn build_menu<R: Runtime>(app: &AppHandle<R>, entries: &[MenuEntry]) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for entry in entries {
        match entry {
            MenuEntry::Item { id, label, enabled } => {
                menu.append(&MenuItem::with_id(app, *id, label, *enabled, None::<&str>)?)?
            }
            MenuEntry::Separator => menu.append(&PredefinedMenuItem::separator(app)?)?,
        }
    }
    Ok(menu)
}

/// Cria o ícone da bandeja com tooltip e menu (FR-004, FR-005, FR-006, FR-021).
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let version = app.package_info().version.to_string();
    let menu = build_menu(app, &menu_entries(&version))?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(&version))
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            if event.id() == QUIT_ITEM_ID {
                app.exit(0);
            } else if event.id() == SETTINGS_ITEM_ID {
                settings_window::open(app);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Algo mudou (atualização, visibilidade, tamanho, tema): o menu é fixo, então
/// só a tela de Configurações, se aberta, precisa saber.
pub fn refresh<R: Runtime>(app: &AppHandle<R>) {
    settings_window::notify_changed(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_shows_name_and_version() {
        assert_eq!(tooltip("0.1.0"), "AI Notch v0.1.0");
        assert_eq!(tooltip("1.12.3"), "AI Notch v1.12.3");
    }

    #[test]
    fn menu_has_only_version_settings_and_quit() {
        assert_eq!(
            menu_entries("0.2.0"),
            vec![
                MenuEntry::Item {
                    id: VERSION_ITEM_ID,
                    label: "AI Notch v0.2.0".to_string(),
                    enabled: false,
                },
                MenuEntry::Item {
                    id: SETTINGS_ITEM_ID,
                    label: "Configurações".to_string(),
                    enabled: true,
                },
                MenuEntry::Separator,
                MenuEntry::Item {
                    id: QUIT_ITEM_ID,
                    label: "Sair".to_string(),
                    enabled: true,
                },
            ]
        );
    }

    #[test]
    fn menu_does_not_change_with_state() {
        // Avisos, atualização e tamanho foram para a tela de Configurações.
        assert_eq!(menu_entries("0.2.0").len(), 4);
    }
}
