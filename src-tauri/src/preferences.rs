//! Preferências do usuário (spec 002, data-model.md, Preferências).
//!
//! Nesta fase só a leitura existe: o tema ativo e a escala vêm daqui. A
//! gravação atômica e as demais regras chegam na história 1 (tasks.md, T013).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::theme::DEFAULT_THEME_ID;

pub const FILE_NAME: &str = "preferences.json";
pub const MIN_SCALE: f64 = 0.5;
pub const MAX_SCALE: f64 = 2.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    pub version: u32,
    pub active_theme: String,
    pub visible: bool,
    pub scale: f64,
    pub position: Option<Position>,
    pub autostart_initialized: bool,
    /// Campos desconhecidos, preservados ao regravar (versões futuras).
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub monitor_name: Option<String>,
    pub monitor_rect: MonitorRect,
    pub fx: f64,
    pub fy: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            version: 1,
            active_theme: DEFAULT_THEME_ID.to_string(),
            visible: true,
            scale: 1.0,
            position: None,
            autostart_initialized: false,
            extra: serde_json::Map::new(),
        }
    }
}

impl Preferences {
    /// Escala dentro da faixa permitida; valor inválido volta para 1,0.
    pub fn clamped_scale(&self) -> f64 {
        if self.scale.is_finite() {
            self.scale.clamp(MIN_SCALE, MAX_SCALE)
        } else {
            1.0
        }
    }
}

/// Lê as preferências; arquivo ausente ou ilegível vira o padrão.
pub fn load(config_dir: &Path) -> Preferences {
    std::fs::read_to_string(config_dir.join(FILE_NAME))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_their_defaults() {
        let prefs: Preferences = serde_json::from_str(r#"{ "activeTheme": "azul" }"#).unwrap();
        assert_eq!(prefs.active_theme, "azul");
        assert_eq!(prefs.scale, 1.0);
        assert!(prefs.visible);
        assert_eq!(prefs.position, None);
    }

    #[test]
    fn missing_or_corrupted_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("ainotch-prefs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let _ = std::fs::remove_file(dir.join(FILE_NAME));
        assert_eq!(load(&dir), Preferences::default());
        std::fs::write(dir.join(FILE_NAME), "{ isto não é json").unwrap();
        assert_eq!(load(&dir), Preferences::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_fields_are_kept_for_rewriting() {
        let prefs: Preferences = serde_json::from_str(r#"{ "futuro": 42 }"#).unwrap();
        let back = serde_json::to_value(&prefs).unwrap();
        assert_eq!(back["futuro"], 42);
    }

    #[test]
    fn scale_is_clamped() {
        let mut prefs = Preferences {
            scale: 3.0,
            ..Default::default()
        };
        assert_eq!(prefs.clamped_scale(), MAX_SCALE);
        prefs.scale = 0.1;
        assert_eq!(prefs.clamped_scale(), MIN_SCALE);
        prefs.scale = f64::NAN;
        assert_eq!(prefs.clamped_scale(), 1.0);
    }
}
