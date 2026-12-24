//! Ícone e menu da bandeja do sistema.
//!
//! Contrato: `specs/001-installable-skeleton/contracts/tray-menu.md`.
//! Os textos e a estrutura do menu são funções puras (testadas abaixo); `create`
//! só traduz esse modelo para a API de bandeja do Tauri.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Runtime};

pub const TRAY_ID: &str = "main";
pub const VERSION_ITEM_ID: &str = "version";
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

/// Menu base: versão (informativa), separador e "Sair" (FR-006).
pub fn base_menu(version: &str) -> Vec<MenuEntry> {
    vec![
        MenuEntry::Item {
            id: VERSION_ITEM_ID,
            label: tooltip(version),
            enabled: false,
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
                let item = MenuItem::with_id(app, *id, label, *enabled, None::<&str>)?;
                menu.append(&item)?;
            }
            MenuEntry::Separator => {
                menu.append(&PredefinedMenuItem::separator(app)?)?;
            }
        }
    }
    Ok(menu)
}

/// Cria o ícone da bandeja com tooltip e menu base (FR-004, FR-005, FR-006).
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let version = app.package_info().version.to_string();
    let menu = build_menu(app, &base_menu(&version))?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(&version))
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            if event.id() == QUIT_ITEM_ID {
                app.exit(0);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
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
    fn base_menu_has_version_separator_and_quit_in_order() {
        let menu = base_menu("0.1.0");
        assert_eq!(
            menu,
            vec![
                MenuEntry::Item {
                    id: VERSION_ITEM_ID,
                    label: "AI Notch v0.1.0".to_string(),
                    enabled: false,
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
    fn version_item_is_informative_only() {
        let menu = base_menu("0.1.0");
        let version_item = menu
            .iter()
            .find(|e| matches!(e, MenuEntry::Item { id, .. } if *id == VERSION_ITEM_ID));
        assert!(matches!(
            version_item,
            Some(MenuEntry::Item { enabled: false, .. })
        ));
    }

    #[test]
    fn quit_is_the_last_item_and_enabled() {
        let menu = base_menu("0.1.0");
        assert!(matches!(
            menu.last(),
            Some(MenuEntry::Item { id, enabled: true, .. }) if *id == QUIT_ITEM_ID
        ));
    }
}
