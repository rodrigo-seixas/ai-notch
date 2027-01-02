//! Preferências do usuário (spec 002, data-model.md, Preferências).
//!
//! Campos ausentes assumem o padrão; arquivo ilegível vira o padrão e é
//! regravado. A gravação é atômica (temporário + renomear), para uma queda no
//! meio da escrita nunca deixar o arquivo pela metade.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::theme::{DEFAULT_THEME_ID, Effect, Shape};

pub const FILE_NAME: &str = "preferences.json";
/// Limites da escala interna: 50% e 175% na tela, contados a partir do
/// padrão (o 100% é a escala 1,15; pedido do Rodrigo, 01/01/2027).
pub const MIN_SCALE: f64 = 0.58;
pub const MAX_SCALE: f64 = 2.01;
/// Versão atual do arquivo. A 2 veio com o tema padrão 20% maior (v0.5.1);
/// a 3, com o tamanho padrão 15% maior (v0.17.0).
pub const CURRENT_VERSION: u32 = 3;
/// Tamanho padrão do notch (v0.17.0, pedido do Rodrigo: 15% maior que o
/// 100% de antes). O botão "Padrão" volta a ele, e desde a 1.0.0 a tela o
/// mostra como 100% (`placement::scale_percent`).
pub const DEFAULT_SCALE: f64 = 1.15;
/// O tema padrão cresceu 20%: o 100% novo é o 120% antigo.
const DEFAULT_THEME_GROWTH: f64 = 1.2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    pub version: u32,
    pub active_theme: String,
    pub visible: bool,
    pub scale: f64,
    pub position: Option<Position>,
    pub autostart_initialized: bool,
    /// Modo, borda, efeito e opacidade (spec 004, data-model.md). Lido campo
    /// a campo: um valor que esta versão não conhece não zera o resto.
    #[serde(deserialize_with = "lenient_visibility")]
    pub visibility: Visibility,
    /// Atalho de teclado (spec 004b, data-model.md), no texto canônico
    /// `Ctrl+Alt+N`. Texto inválido vale como sem atalho.
    #[serde(
        deserialize_with = "lenient_shortcut",
        skip_serializing_if = "Option::is_none"
    )]
    pub shortcut: Option<String>,
    /// Forma escolhida pelo usuário (spec 006, data-model.md). Valor
    /// desconhecido vale como sem escolha: fica a forma do tema.
    #[serde(
        deserialize_with = "lenient_shape",
        skip_serializing_if = "Option::is_none"
    )]
    pub shape: Option<Shape>,
    /// Busca automática de atualizações (spec 007, data-model.md). Ausente
    /// vale ligada; valor que não é booleano vale como ausente.
    #[serde(
        deserialize_with = "lenient_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_update: Option<bool>,
    /// Traço do anel da semana (spec 013). Ausente ou desconhecido: contínuo.
    #[serde(
        deserialize_with = "lenient_week_ring",
        skip_serializing_if = "Option::is_none"
    )]
    pub week_ring: Option<WeekRing>,
    /// Quais IAs o notch mostra e em que ordem (spec 016). Ausente: todas,
    /// na ordem padrão. Entradas que esta versão não entende são ignoradas.
    #[serde(
        deserialize_with = "lenient_notch_providers",
        skip_serializing_if = "Option::is_none"
    )]
    pub notch_providers: Option<Vec<NotchProvider>>,
    /// Esconder o notch com um app em tela cheia (spec 022). Ausente ou
    /// inválido: ligado.
    #[serde(
        deserialize_with = "lenient_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub hide_in_fullscreen: Option<bool>,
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

/// Modo de visibilidade (spec 004, FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Always,
    Hover,
}

/// Borda onde o notch está encostado (spec 004, FR-008 a FR-011).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Edge {
    Top,
    Bottom,
    /// Laterais, com o notch na vertical (spec 014).
    Left,
    Right,
    #[default]
    Free,
}

pub const MIN_REST_OPACITY: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Visibility {
    pub mode: Mode,
    pub edge: Edge,
    /// `None`: usa o efeito do tema.
    pub effect: Option<Effect>,
    /// `None`: usa a opacidade do tema.
    pub rest_opacity: Option<f64>,
}

/// Opacidade em repouso em passos de 10%, de 30% a 100% (FR-015). Também
/// converte a opacidade do tema, que aceita de 0,2 a 1,0 (research.md R8).
pub fn round_rest_opacity(value: f64) -> f64 {
    if !value.is_finite() {
        return 1.0;
    }
    ((value * 10.0).round() / 10.0).clamp(MIN_REST_OPACITY, 1.0)
}

fn lenient_shortcut<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .and_then(crate::shortcut::Shortcut::parse)
        .map(|s| s.to_string()))
}

fn lenient_shape<'de, D>(deserializer: D) -> Result<Option<Shape>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_str().and_then(Shape::from_id))
}

/// Traço do anel de fora, o da semana (spec 013).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekRing {
    #[default]
    Solid,
    Dotted,
}

fn lenient_week_ring<'de, D>(deserializer: D) -> Result<Option<WeekRing>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

/// IAs que o notch conhece, na ordem padrão (spec 016).
pub const NOTCH_PROVIDERS: [&str; 5] = ["claude", "codex", "grok", "copilot", "gemini"];

/// Uma IA na lista do notch: aparece ou não (spec 016, data-model.md).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotchProvider {
    pub id: String,
    pub shown: bool,
}

fn lenient_notch_providers<'de, D>(deserializer: D) -> Result<Option<Vec<NotchProvider>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_array().map(|list| {
        list.iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect()
    }))
}

/// Lista completa e sem repetição: a ordem salva para as IAs conhecidas e,
/// no fim, as que faltam (uma IA nova aparece ligada).
pub fn notch_providers(saved: Option<&[NotchProvider]>) -> Vec<(&'static str, bool)> {
    let mut out: Vec<(&'static str, bool)> = Vec::new();
    for entry in saved.unwrap_or_default() {
        if let Some(id) = NOTCH_PROVIDERS.iter().find(|k| **k == entry.id)
            && !out.iter().any(|(o, _)| o == id)
        {
            out.push((id, entry.shown));
        }
    }
    for id in NOTCH_PROVIDERS {
        if !out.iter().any(|(o, _)| *o == id) {
            out.push((id, true));
        }
    }
    out
}

fn lenient_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value.as_bool())
}

fn lenient_visibility<'de, D>(deserializer: D) -> Result<Visibility, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    fn field<T: serde::de::DeserializeOwned>(value: &serde_json::Value, key: &str) -> Option<T> {
        serde_json::from_value(value.get(key)?.clone()).ok()
    }
    let defaults = Visibility::default();
    Ok(Visibility {
        mode: field(&value, "mode").unwrap_or(defaults.mode),
        edge: field(&value, "edge").unwrap_or(defaults.edge),
        effect: field(&value, "effect"),
        rest_opacity: field::<f64>(&value, "restOpacity").map(round_rest_opacity),
    })
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            version: CURRENT_VERSION,
            active_theme: DEFAULT_THEME_ID.to_string(),
            visible: true,
            scale: DEFAULT_SCALE,
            position: None,
            autostart_initialized: false,
            visibility: Visibility::default(),
            shortcut: None,
            shape: None,
            auto_update: None,
            week_ring: None,
            notch_providers: None,
            hide_in_fullscreen: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl Preferences {
    /// Busca de atualizações ligada (spec 007, FR-005): o padrão é ligada.
    pub fn auto_update_enabled(&self) -> bool {
        self.auto_update.unwrap_or(true)
    }

    /// Esconder com um app em tela cheia (spec 022): o padrão é ligado.
    pub fn hide_in_fullscreen_enabled(&self) -> bool {
        self.hide_in_fullscreen.unwrap_or(true)
    }

    /// IAs ligadas no notch, na ordem escolhida (spec 016).
    pub fn shown_providers(&self) -> Vec<&'static str> {
        notch_providers(self.notch_providers.as_deref())
            .into_iter()
            .filter(|(_, shown)| *shown)
            .map(|(id, _)| id)
            .collect()
    }

    /// Escala dentro da faixa permitida; valor inválido volta para 1,0.
    pub fn clamped_scale(&self) -> f64 {
        if self.scale.is_finite() {
            self.scale.clamp(MIN_SCALE, MAX_SCALE)
        } else {
            DEFAULT_SCALE
        }
    }
}

/// Lê as preferências; arquivo ausente ou ilegível vira o padrão.
#[cfg(test)]
pub fn load(config_dir: &Path) -> Preferences {
    read(config_dir).unwrap_or_default()
}

fn read(config_dir: &Path) -> Option<Preferences> {
    let text = std::fs::read_to_string(config_dir.join(FILE_NAME)).ok()?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    serde_json::from_str(text).ok()
}

/// Como `load`, mas regrava o padrão quando o arquivo existe e está
/// corrompido (caso de borda "arquivo de preferências corrompido").
pub fn load_or_repair(config_dir: &Path) -> Preferences {
    if let Some(prefs) = read(config_dir) {
        let migrated = migrate(prefs.clone());
        if migrated != prefs {
            let _ = save(config_dir, &migrated);
        }
        return migrated;
    }
    let prefs = Preferences::default();
    if config_dir.join(FILE_NAME).exists() {
        let _ = save(config_dir, &prefs);
    }
    prefs
}

/// Atualiza preferências de versões antigas. Da 1 para a 2, quem usa o tema
/// padrão mantém o mesmo tamanho na tela: a escala é dividida por 1,2 (o
/// 120% antigo vira 100%). Temas do usuário não mudaram de tamanho.
pub fn migrate(mut prefs: Preferences) -> Preferences {
    if prefs.version < 2 {
        if prefs.active_theme == DEFAULT_THEME_ID {
            let scale = prefs.clamped_scale() / DEFAULT_THEME_GROWTH;
            prefs.scale = ((scale * 100.0).round() / 100.0).clamp(MIN_SCALE, MAX_SCALE);
        }
        prefs.version = 2;
    }
    if prefs.version < 3 {
        // Todo notch cresce 15%, como o padrão novo: quem estava no padrão
        // antigo (100%) passa ao novo (115%).
        // Escala ilegível já vira o padrão novo; não cresce de novo.
        prefs.scale = if prefs.scale.is_finite() {
            let scale = prefs.clamped_scale() * DEFAULT_SCALE;
            ((scale * 100.0).round() / 100.0).clamp(MIN_SCALE, MAX_SCALE)
        } else {
            DEFAULT_SCALE
        };
        prefs.version = 3;
    }
    prefs
}

/// Grava num arquivo temporário e renomeia por cima do atual. Se a escrita
/// falhar, o arquivo anterior fica intacto.
pub fn save(config_dir: &Path, prefs: &Preferences) -> io::Result<()> {
    std::fs::create_dir_all(config_dir)?;
    let text = serde_json::to_string_pretty(prefs).map_err(io::Error::other)?;
    let tmp = config_dir.join(format!("{FILE_NAME}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, config_dir.join(FILE_NAME))
}

/// Segunda execução do atalho: o notch volta a aparecer (FR-005).
pub fn on_second_instance(prefs: Preferences) -> Preferences {
    Preferences {
        visible: true,
        ..prefs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_their_defaults() {
        let prefs: Preferences = serde_json::from_str(r#"{ "activeTheme": "azul" }"#).unwrap();
        assert_eq!(prefs.active_theme, "azul");
        assert_eq!(prefs.scale, DEFAULT_SCALE);
        assert!(prefs.visible);
        assert_eq!(prefs.position, None);
    }

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("ainotch-prefs-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_gives_defaults_without_creating_it() {
        let dir = TempDir::new("ausente");
        assert_eq!(load_or_repair(&dir.0), Preferences::default());
        assert!(!dir.0.join(FILE_NAME).exists());
    }

    #[test]
    fn corrupted_file_gives_defaults_and_is_rewritten() {
        let dir = TempDir::new("corrompido");
        std::fs::write(dir.0.join(FILE_NAME), "{ isto não é json").unwrap();
        assert_eq!(load(&dir.0), Preferences::default());
        assert_eq!(load_or_repair(&dir.0), Preferences::default());
        let text = std::fs::read_to_string(dir.0.join(FILE_NAME)).unwrap();
        assert!(serde_json::from_str::<Preferences>(&text).is_ok());
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = TempDir::new("ida-e-volta");
        let prefs = Preferences {
            visible: false,
            scale: 1.3,
            ..Default::default()
        };
        save(&dir.0, &prefs).unwrap();
        assert_eq!(load(&dir.0), prefs);
        assert!(!dir.0.join(format!("{FILE_NAME}.tmp")).exists());
    }

    #[test]
    fn failed_write_keeps_the_previous_file() {
        let dir = TempDir::new("falha");
        let before = Preferences {
            active_theme: "azul".into(),
            ..Default::default()
        };
        save(&dir.0, &before).unwrap();
        // Um diretório no lugar do temporário faz a escrita falhar.
        std::fs::create_dir(dir.0.join(format!("{FILE_NAME}.tmp"))).unwrap();
        let after = Preferences {
            visible: false,
            ..Default::default()
        };
        assert!(save(&dir.0, &after).is_err());
        assert_eq!(load(&dir.0), before);
    }

    #[test]
    fn unknown_fields_survive_a_save() {
        let dir = TempDir::new("desconhecido");
        std::fs::write(dir.0.join(FILE_NAME), r#"{ "futuro": { "a": 1 } }"#).unwrap();
        let prefs = load(&dir.0);
        save(
            &dir.0,
            &Preferences {
                visible: false,
                ..prefs
            },
        )
        .unwrap();
        let text = std::fs::read_to_string(dir.0.join(FILE_NAME)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["futuro"]["a"], 1);
        assert_eq!(value["visible"], false);
    }

    #[test]
    fn second_instance_only_turns_visible_on() {
        let prefs = Preferences {
            visible: false,
            scale: 1.5,
            active_theme: "azul".into(),
            ..Default::default()
        };
        let after = on_second_instance(prefs.clone());
        assert!(after.visible);
        assert_eq!(
            Preferences {
                visible: false,
                ..after
            },
            prefs
        );
    }

    #[test]
    fn unknown_fields_are_kept_for_rewriting() {
        let prefs: Preferences = serde_json::from_str(r#"{ "futuro": 42 }"#).unwrap();
        let back = serde_json::to_value(&prefs).unwrap();
        assert_eq!(back["futuro"], 42);
    }

    #[test]
    fn preferences_from_version_0_4_1_get_the_visibility_defaults() {
        let text = r#"{ "version": 1, "activeTheme": "padrao", "visible": true, "scale": 1.2,
            "position": null, "autostartInitialized": true }"#;
        let prefs: Preferences = serde_json::from_str(text).unwrap();
        assert_eq!(prefs.visibility, Visibility::default());
        assert_eq!(prefs.visibility.mode, Mode::Always);
        assert_eq!(prefs.scale, 1.2);
    }

    #[test]
    fn unknown_visibility_values_do_not_reset_the_other_preferences() {
        let text = r#"{ "activeTheme": "azul", "scale": 1.5,
            "visibility": { "mode": "hover", "edge": "diagonal", "effect": "explode", "restOpacity": "x" } }"#;
        let prefs: Preferences = serde_json::from_str(text).unwrap();
        assert_eq!(prefs.active_theme, "azul");
        assert_eq!(prefs.scale, 1.5);
        assert_eq!(prefs.visibility.mode, Mode::Hover);
        assert_eq!(prefs.visibility.edge, Edge::Free);
        assert_eq!(prefs.visibility.effect, None);
        assert_eq!(prefs.visibility.rest_opacity, None);
    }

    #[test]
    fn side_edges_are_read_and_saved() {
        // Spec 014 (contracts/side-edges.md).
        for (text, edge) in [("left", Edge::Left), ("right", Edge::Right)] {
            let json = format!(r#"{{ "visibility": {{ "edge": "{text}" }} }}"#);
            let prefs: Preferences = serde_json::from_str(&json).unwrap();
            assert_eq!(prefs.visibility.edge, edge);
            let back = serde_json::to_value(&prefs).unwrap();
            assert_eq!(back["visibility"]["edge"], text);
        }
    }

    #[test]
    fn hiding_in_fullscreen_defaults_on_and_is_read_leniently() {
        // Spec 022, FR-003: quem atualiza da 1.0.1 não tem o campo.
        let old: Preferences = serde_json::from_str(r#"{ "scale": 1.5 }"#).unwrap();
        assert!(old.hide_in_fullscreen_enabled());
        let odd: Preferences =
            serde_json::from_str(r#"{ "scale": 1.5, "hideInFullscreen": "sim" }"#).unwrap();
        assert_eq!((odd.hide_in_fullscreen, odd.scale), (None, 1.5));
        let off: Preferences = serde_json::from_str(r#"{ "hideInFullscreen": false }"#).unwrap();
        assert!(!off.hide_in_fullscreen_enabled());
        let again: Preferences =
            serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert!(!again.hide_in_fullscreen_enabled());
    }

    #[test]
    fn auto_update_defaults_on_and_is_read_leniently() {
        // Arquivo da 0.8.1, sem o campo: a busca continua ligada.
        let old: Preferences = serde_json::from_str(r#"{ "activeTheme": "azul" }"#).unwrap();
        assert!(old.auto_update_enabled());
        let odd: Preferences =
            serde_json::from_str(r#"{ "activeTheme": "azul", "scale": 1.5, "autoUpdate": "não" }"#)
                .unwrap();
        assert_eq!(odd.auto_update, None);
        assert_eq!((odd.active_theme.as_str(), odd.scale), ("azul", 1.5));
        let off: Preferences = serde_json::from_str(r#"{ "autoUpdate": false }"#).unwrap();
        assert!(!off.auto_update_enabled());
        let again: Preferences =
            serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert_eq!(again.auto_update, Some(false));
        let none = serde_json::to_string(&Preferences::default()).unwrap();
        assert!(
            !none.contains("autoUpdate"),
            "sem escolha, o campo não é gravado"
        );
    }

    #[test]
    fn shape_is_read_leniently_and_written_back_the_same() {
        let text = r#"{ "activeTheme": "azul", "scale": 1.5, "shape": "star" }"#;
        let prefs: Preferences = serde_json::from_str(text).unwrap();
        assert_eq!(
            prefs.shape, None,
            "forma desconhecida vale como sem escolha"
        );
        assert_eq!((prefs.active_theme.as_str(), prefs.scale), ("azul", 1.5));
        for (text, shape) in [
            ("card", Shape::Card),
            ("drop", Shape::Drop),
            ("pill", Shape::Pill),
            ("punch", Shape::Punch),
            ("split", Shape::Split),
            ("liquid", Shape::Liquid),
        ] {
            let json = format!(r#"{{ "shape": "{text}" }}"#);
            let prefs: Preferences = serde_json::from_str(&json).unwrap();
            assert_eq!(prefs.shape, Some(shape));
            let again: Preferences =
                serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
            assert_eq!(again.shape, Some(shape));
        }
        let none = serde_json::to_string(&Preferences::default()).unwrap();
        assert!(
            !none.contains("\"shape\""),
            "sem escolha, o campo não é gravado"
        );
    }

    #[test]
    fn zoom_blur_and_dissolve_are_read_and_written_back_the_same() {
        for (text, effect) in [
            ("zoom", Effect::Zoom),
            ("blur", Effect::Blur),
            ("dissolve", Effect::Dissolve),
        ] {
            let json = format!(r#"{{ "visibility": {{ "mode": "hover", "effect": "{text}" }} }}"#);
            let prefs: Preferences = serde_json::from_str(&json).unwrap();
            assert_eq!(prefs.visibility.effect, Some(effect));
            let again: Preferences =
                serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
            assert_eq!(again.visibility.effect, Some(effect));
        }
    }

    #[test]
    fn visibility_that_is_not_an_object_takes_the_defaults() {
        let prefs: Preferences =
            serde_json::from_str(r#"{ "activeTheme": "azul", "visibility": 7 }"#).unwrap();
        assert_eq!(prefs.active_theme, "azul");
        assert_eq!(prefs.visibility, Visibility::default());
    }

    #[test]
    fn rest_opacity_is_rounded_and_clamped() {
        assert_eq!(round_rest_opacity(0.2), 0.3);
        assert_eq!(round_rest_opacity(0.85), 0.9);
        assert_eq!(round_rest_opacity(0.64), 0.6);
        assert_eq!(round_rest_opacity(1.4), 1.0);
        assert_eq!(round_rest_opacity(f64::NAN), 1.0);
        let prefs: Preferences =
            serde_json::from_str(r#"{ "visibility": { "restOpacity": 0.12 } }"#).unwrap();
        assert_eq!(prefs.visibility.rest_opacity, Some(0.3));
    }

    #[test]
    fn visibility_round_trips() {
        let dir = TempDir::new("visibilidade");
        let prefs = Preferences {
            visibility: Visibility {
                mode: Mode::Hover,
                edge: Edge::Top,
                effect: Some(Effect::Slide),
                rest_opacity: Some(0.6),
            },
            ..Default::default()
        };
        save(&dir.0, &prefs).unwrap();
        assert_eq!(load(&dir.0), prefs);
    }

    #[test]
    fn version_1_keeps_the_same_size_on_screen_with_the_bigger_default_theme() {
        let old = |scale: f64, theme: &str| Preferences {
            version: 1,
            scale,
            active_theme: theme.into(),
            ..Default::default()
        };
        // Da versão 1, passa pela 2 (divide por 1,2 no tema padrão) e pela 3
        // (todo notch 15% maior, v0.17.0).
        assert_eq!(migrate(old(1.2, "padrao")).scale, 1.15);
        assert_eq!(migrate(old(1.0, "padrao")).scale, 0.95);
        assert_eq!(migrate(old(2.0, "padrao")).scale, 1.92);
        // Tema do usuário: só o crescimento da versão 3.
        assert_eq!(migrate(old(1.2, "azul")).scale, 1.38);
        assert_eq!(migrate(old(1.2, "azul")).version, CURRENT_VERSION);
        // Já migrado: não divide de novo.
        let done = migrate(old(1.2, "padrao"));
        assert_eq!(migrate(done.clone()), done);
    }

    #[test]
    fn migration_is_saved_once() {
        let dir = TempDir::new("migracao");
        std::fs::write(
            dir.0.join(FILE_NAME),
            r#"{ "version": 1, "activeTheme": "padrao", "scale": 1.2 }"#,
        )
        .unwrap();
        let prefs = load_or_repair(&dir.0);
        assert_eq!((prefs.version, prefs.scale), (3, 1.15));
        assert_eq!(load(&dir.0).scale, 1.15);
        assert_eq!(load_or_repair(&dir.0).scale, 1.15);
    }

    #[test]
    fn version_2_grows_fifteen_percent_once() {
        let v2 = |scale: f64| Preferences {
            version: 2,
            scale,
            ..Default::default()
        };
        // O 100% de antes vira o padrão novo; os outros crescem junto.
        assert_eq!(migrate(v2(1.0)).scale, DEFAULT_SCALE);
        assert_eq!(migrate(v2(1.5)).scale, 1.73);
        assert_eq!(migrate(v2(2.0)).scale, MAX_SCALE);
        assert_eq!(migrate(v2(0.5)).scale, 0.67);
        assert_eq!(migrate(v2(f64::NAN)).scale, DEFAULT_SCALE);
        let done = migrate(v2(1.0));
        assert_eq!(migrate(done.clone()), done);
    }

    #[test]
    fn new_installs_start_at_version_2() {
        assert_eq!(Preferences::default().version, CURRENT_VERSION);
        let prefs: Preferences = serde_json::from_str("{}").unwrap();
        assert_eq!(migrate(prefs).scale, DEFAULT_SCALE);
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
        assert_eq!(prefs.clamped_scale(), DEFAULT_SCALE);
    }

    #[test]
    fn shortcut_is_read_leniently_and_kept_canonical() {
        let p: Preferences =
            serde_json::from_str(r#"{"shortcut":"Alt+Ctrl+N","scale":1.5}"#).unwrap();
        assert_eq!(p.shortcut.as_deref(), Some("Ctrl+Alt+N"));
        // Inválido ou de outro tipo: sem atalho, e o resto fica.
        for bad in [r#""N""#, "42", r#""Ctrl+Alt+Q""#] {
            let text = format!(r#"{{"shortcut":{bad},"scale":1.5,"activeTheme":"azul"}}"#);
            let p: Preferences = serde_json::from_str(&text).unwrap();
            assert_eq!(p.shortcut, None, "{bad}");
            assert_eq!((p.scale, p.active_theme.as_str()), (1.5, "azul"));
        }
        // Preferências da v0.6.0, sem o campo; e nada é gravado sem atalho.
        let old: Preferences = serde_json::from_str(r#"{"visible":true}"#).unwrap();
        assert_eq!(old.shortcut, None);
        assert!(
            serde_json::to_value(&old)
                .unwrap()
                .get("shortcut")
                .is_none()
        );
    }

    #[test]
    fn notch_providers_are_lenient_complete_and_ordered() {
        // Ausente: todas, na ordem padrão.
        let p = Preferences::default();
        assert_eq!(
            p.shown_providers(),
            ["claude", "codex", "grok", "copilot", "gemini"]
        );
        // Ordem salva, IA desligada, repetida, desconhecida e entrada estranha.
        let raw = r#"{"notchProviders":[{"id":"grok","shown":true},{"id":"claude","shown":false},
            {"id":"grok","shown":false},{"id":"muse","shown":true},42,{"id":"codex"}]}"#;
        let p: Preferences = serde_json::from_str(raw).unwrap();
        assert_eq!(
            notch_providers(p.notch_providers.as_deref()),
            [
                ("grok", true),
                ("claude", false),
                ("codex", true),
                ("copilot", true),
                ("gemini", true)
            ]
        );
        assert_eq!(p.shown_providers(), ["grok", "codex", "copilot", "gemini"]);
        // Valor que não é lista vale como ausente; regravar mantém a escolha.
        let p: Preferences = serde_json::from_str(r#"{"notchProviders":"x"}"#).unwrap();
        assert_eq!(p.notch_providers, None);
        let p = Preferences {
            notch_providers: Some(vec![NotchProvider {
                id: "codex".into(),
                shown: false,
            }]),
            ..Default::default()
        };
        let back: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(
            back.shown_providers(),
            ["claude", "grok", "copilot", "gemini"]
        );
    }

    #[test]
    fn week_ring_is_lenient_and_defaults_to_solid() {
        let p: Preferences = serde_json::from_str(r#"{"weekRing":"dotted"}"#).unwrap();
        assert_eq!(p.week_ring, Some(WeekRing::Dotted));
        let p: Preferences = serde_json::from_str(r#"{"weekRing":"zigzag"}"#).unwrap();
        assert_eq!(p.week_ring, None);
        let p: Preferences = serde_json::from_str("{}").unwrap();
        assert_eq!(p.week_ring.unwrap_or_default(), WeekRing::Solid);
        let json = serde_json::to_value(Preferences {
            week_ring: Some(WeekRing::Dotted),
            ..Preferences::default()
        })
        .unwrap();
        assert_eq!(json["weekRing"], "dotted");
    }
}
