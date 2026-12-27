//! Ícone e menu da bandeja do sistema.
//!
//! Contrato: `specs/001-installable-skeleton/contracts/tray-menu.md`.
//! Os textos e a estrutura do menu são funções puras (testadas abaixo); `create`
//! só traduz esse modelo para a API de bandeja do Tauri.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Runtime};

use std::sync::Mutex;

use crate::notch_window::NotchRuntime;
use crate::theme::{ThemeError, ThemeWarning};
use crate::update::{self, UpdateMenuItem, UpdateRuntime};

pub const TRAY_ID: &str = "main";
pub const VERSION_ITEM_ID: &str = "version";
pub const QUIT_ITEM_ID: &str = "quit";
pub const UPDATE_ITEM_ID: &str = "update";
pub const THEME_INVALID_ITEM_ID: &str = "theme-invalid";
pub const LOW_CONTRAST_ITEM_ID: &str = "theme-low-contrast";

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
#[cfg(test)]
fn base_menu(version: &str) -> Vec<MenuEntry> {
    menu_entries(version, &[], None)
}

/// Menu completo: versão, avisos de tema (spec 002, itens 2a e 2b), item de
/// atualização (quando houver), separador e "Sair".
pub fn menu_entries(
    version: &str,
    theme_warnings: &[ThemeWarning],
    update: Option<UpdateMenuItem>,
) -> Vec<MenuEntry> {
    let mut entries = vec![MenuEntry::Item {
        id: VERSION_ITEM_ID,
        label: tooltip(version),
        enabled: false,
    }];
    for warning in theme_warnings {
        if let ThemeWarning::ThemeInvalid(error) = warning {
            entries.push(MenuEntry::Item {
                id: THEME_INVALID_ITEM_ID,
                label: theme_invalid_label(*error),
                enabled: false,
            });
        }
    }
    if theme_warnings.contains(&ThemeWarning::LowContrast) {
        entries.push(MenuEntry::Item {
            id: LOW_CONTRAST_ITEM_ID,
            label: "Tema com contraste baixo: o texto pode ficar ilegível".to_string(),
            enabled: false,
        });
    }
    if let Some(item) = update {
        entries.push(MenuEntry::Item {
            id: UPDATE_ITEM_ID,
            label: item.label,
            enabled: item.enabled,
        });
    }
    entries.push(MenuEntry::Separator);
    entries.push(MenuEntry::Item {
        id: QUIT_ITEM_ID,
        label: "Sair".to_string(),
        enabled: true,
    });
    entries
}

/// Texto do item 2a, com o motivo entre parênteses para o usuário saber o
/// que corrigir no arquivo (o motivo nunca inclui o conteúdo do arquivo).
pub fn theme_invalid_label(error: ThemeError) -> String {
    format!("Tema com erro ({error}): usando o padrão")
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
    let menu = build_menu(app, &menu_entries(&version, &theme_warnings(app), None))?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(&version))
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            if event.id() == QUIT_ITEM_ID {
                app.exit(0);
            } else if event.id() == UPDATE_ITEM_ID {
                update::start_install(app);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn theme_warnings<R: Runtime>(app: &AppHandle<R>) -> Vec<ThemeWarning> {
    app.try_state::<Mutex<NotchRuntime>>()
        .map(|rt| rt.lock().unwrap().warnings())
        .unwrap_or_default()
}

/// Reconstrói o menu a partir do estado atual da atualização e do tema.
pub fn refresh<R: Runtime>(app: &AppHandle<R>) {
    let version = app.package_info().version.to_string();
    let item = app
        .try_state::<UpdateRuntime>()
        .and_then(|rt| rt.machine.lock().unwrap().menu_item());
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Ok(menu) = build_menu(app, &menu_entries(&version, &theme_warnings(app), item)) {
        let _ = tray.set_menu(Some(menu));
    }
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
    fn update_item_goes_between_version_and_separator() {
        let menu = menu_entries(
            "0.1.0",
            &[],
            Some(UpdateMenuItem {
                label: "Atualizar para v0.1.1".into(),
                enabled: true,
            }),
        );
        assert_eq!(menu.len(), 4);
        assert_eq!(
            menu[1],
            MenuEntry::Item {
                id: UPDATE_ITEM_ID,
                label: "Atualizar para v0.1.1".into(),
                enabled: true,
            }
        );
        assert_eq!(menu[2], MenuEntry::Separator);
    }

    #[test]
    fn theme_warnings_appear_after_version_only_when_present() {
        let ids = |warnings: &[ThemeWarning]| -> Vec<&'static str> {
            menu_entries("0.1.0", warnings, None)
                .into_iter()
                .filter_map(|e| match e {
                    MenuEntry::Item { id, enabled, .. } => {
                        if id != VERSION_ITEM_ID && id != QUIT_ITEM_ID {
                            assert!(!enabled, "aviso {id} deve ser desabilitado");
                        }
                        Some(id)
                    }
                    MenuEntry::Separator => None,
                })
                .collect()
        };
        assert_eq!(ids(&[]), vec![VERSION_ITEM_ID, QUIT_ITEM_ID]);
        assert_eq!(
            ids(&[ThemeWarning::ThemeInvalid(ThemeError::NotFound)]),
            vec![VERSION_ITEM_ID, THEME_INVALID_ITEM_ID, QUIT_ITEM_ID]
        );
        assert_eq!(
            ids(&[ThemeWarning::LowContrast]),
            vec![VERSION_ITEM_ID, LOW_CONTRAST_ITEM_ID, QUIT_ITEM_ID]
        );
    }

    #[test]
    fn theme_invalid_label_says_the_reason() {
        assert_eq!(
            theme_invalid_label(ThemeError::NotFound),
            "Tema com erro (arquivo não encontrado): usando o padrão"
        );
        assert_eq!(
            theme_invalid_label(ThemeError::Field("colors.text")),
            "Tema com erro (valor inválido em colors.text): usando o padrão"
        );
    }

    #[test]
    fn update_item_comes_after_theme_warnings() {
        let menu = menu_entries(
            "0.1.0",
            &[ThemeWarning::LowContrast],
            Some(UpdateMenuItem {
                label: "Atualizar para v0.1.1".into(),
                enabled: true,
            }),
        );
        assert!(matches!(&menu[1], MenuEntry::Item { id, .. } if *id == LOW_CONTRAST_ITEM_ID));
        assert!(matches!(&menu[2], MenuEntry::Item { id, .. } if *id == UPDATE_ITEM_ID));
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
