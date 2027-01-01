//! Tema do notch (spec 002, história 4).
//!
//! Contrato: `specs/002-notch-base/contracts/theme-format.md`; regras de cada
//! campo em `specs/002-notch-base/data-model.md` (Tema). Tudo aqui é função
//! pura ou leitura de arquivo: o app nunca grava na pasta de temas (FR-016).

use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const DEFAULT_THEME_ID: &str = "padrao";
pub const MAX_THEME_BYTES: u64 = 64 * 1024;
pub const MIN_CONTRAST: f64 = 4.5;
const DEFAULT_THEME_JSON: &str = include_str!("themes/padrao.json");

/// Tema validado, com os padrões dos campos opcionais já aplicados.
/// É o formato que o frontend recebe em `get_notch_state`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub shape: Shape,
    /// Medidas do Cartão e da Gota (spec 006, data-model.md).
    pub shapes: Shapes,
    pub size: Size,
    pub corner_radius: f64,
    pub colors: Colors,
    pub border_width: f64,
    pub shadow: Option<Shadow>,
    pub font: Font,
    pub opacity: f64,
    pub show_icon: bool,
    /// Anel e card de consumo (spec 003, contracts/theme-usage.md).
    pub usage: Usage,
    /// Traço, tempos e efeito do modo escondido (spec 004,
    /// contracts/theme-visibility.md).
    pub visibility: ThemeVisibility,
}

/// Forma do notch (spec 006, FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shape {
    Pill,
    Card,
    Drop,
    /// Furo na tela: um círculo por IA (spec 010).
    Punch,
    /// Dividido: uma pílula por IA (spec 010).
    Split,
    /// Líquido: bolhas ligadas como líquido (spec 010).
    Liquid,
}

impl Shape {
    /// Lê o texto do tema; desconhecido é `None`, para o aviso citar o campo.
    pub fn from_id(id: &str) -> Option<Shape> {
        match id {
            "pill" => Some(Shape::Pill),
            "card" => Some(Shape::Card),
            "drop" => Some(Shape::Drop),
            "punch" => Some(Shape::Punch),
            "split" => Some(Shape::Split),
            "liquid" => Some(Shape::Liquid),
            _ => None,
        }
    }
}

/// Medidas do Cartão (spec 006, data-model.md).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CardShape {
    pub width: f64,
    pub row_height: f64,
    pub padding: f64,
    pub corner_radius: f64,
}

impl Default for CardShape {
    fn default() -> Self {
        CardShape {
            width: 280.0,
            row_height: 34.0,
            padding: 8.0,
            corner_radius: 12.0,
        }
    }
}

/// Medidas da Gota (spec 006, data-model.md e research.md R3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DropShape {
    pub width: f64,
    pub width_two: f64,
    /// Largura do corpo com 3 IAs (spec 010, research.md R4); ausente,
    /// cresce de `widthTwo` 1,7 vez o que `widthTwo` cresce de `width`
    /// (o terceiro anel e o texto dele precisam de mais que o segundo).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_three: Option<f64>,
    pub height: f64,
    pub shoulder_radius: f64,
}

impl Default for DropShape {
    fn default() -> Self {
        DropShape {
            width: 96.0,
            width_two: 152.0,
            width_three: None,
            height: 40.0,
            shoulder_radius: 10.0,
        }
    }
}

impl DropShape {
    /// Largura do corpo para `rows` IAs.
    pub fn body_for(&self, rows: u8) -> f64 {
        let three = self
            .width_three
            .unwrap_or(self.width_two + 1.7 * (self.width_two - self.width));
        match rows {
            0 | 1 => self.width,
            2 => self.width_two,
            3 => three,
            // Cada IA a mais cresce o que a terceira cresceu (v0.17.0).
            n => three + f64::from(n - 3) * (three - self.width_two),
        }
    }
}

/// Medidas das formas com uma parte por IA (spec 010, research.md R1).
/// `size` é o diâmetro no Furo e a largura de cada pílula ou bolha no
/// Dividido e no Líquido; a altura destes vem de `size.height` do tema.
/// Lê a seção com o padrão de cada campo ausente.
macro_rules! parts_default {
    ($name:ident, $size:expr, $gap:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name {
            pub size: f64,
            pub gap: f64,
        }
        impl Default for $name {
            fn default() -> Self {
                $name {
                    size: $size,
                    gap: $gap,
                }
            }
        }
    };
}

parts_default!(PunchShape, 64.0, 12.0);
parts_default!(SplitShape, 104.0, 12.0);
parts_default!(LiquidShape, 96.0, 6.0);

/// Seção `shapes` do tema; todo campo ausente usa o padrão.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Shapes {
    pub card: CardShape,
    pub drop: DropShape,
    pub punch: PunchShape,
    pub split: SplitShape,
    pub liquid: LiquidShape,
}

/// Efeito de entrada e saída do notch (spec 004, FR-013; Zoom e Desfoque
/// na spec 004b, FR-012; Dissolver na spec 009).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    None,
    Fade,
    Slide,
    Zoom,
    Blur,
    Dissolve,
}

/// Seção `visibility` do tema; todo campo ausente usa o padrão
/// (spec 004, data-model.md).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeVisibility {
    pub strip_thickness: f64,
    /// Fração da largura da pílula, centralizada (spec 004b, R1).
    pub strip_length: f64,
    pub strip_color: String,
    /// Borda interna de destaque do traço (spec 004b, R1).
    pub strip_border_color: String,
    pub reveal_delay_ms: u32,
    pub hide_delay_ms: u32,
    pub snap_distance: f64,
    pub effect: Effect,
    pub effect_ms: u32,
}

impl Default for ThemeVisibility {
    fn default() -> Self {
        ThemeVisibility {
            strip_thickness: 6.0,
            strip_length: 0.5,
            strip_color: "#000000B3".to_string(),
            strip_border_color: "#FFFFFF66".to_string(),
            reveal_delay_ms: 150,
            hide_delay_ms: 600,
            snap_distance: 24.0,
            effect: Effect::Fade,
            effect_ms: 320,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub colors: UsageColors,
    pub stale_opacity: f64,
    pub warning_at: f64,
    pub critical_at: f64,
    pub ring_width: f64,
    pub card: Card,
    /// Segundos que uma IA sem login fica no notch como "!" antes de sumir
    /// (spec 011, FR-009 e FR-012); ausente vale o padrão dos provedores.
    #[serde(
        default,
        rename = "disconnectedHideSeconds",
        skip_serializing_if = "Option::is_none"
    )]
    pub disconnected_hide_seconds: Option<f64>,
}

impl Usage {
    /// Tempo do "!" da IA sem login, em ms (spec 011).
    pub fn disconnected_hide_ms(&self) -> i64 {
        self.disconnected_hide_seconds
            .map_or(crate::provider::DEFAULT_HIDE_AFTER_MS, |s| {
                (s * 1000.0).round() as i64
            })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageColors {
    pub normal: String,
    pub warning: String,
    pub critical: String,
    pub track: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub background: String,
    pub text: String,
    pub muted: String,
    pub width: f64,
    pub corner_radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub width: f64,
    pub height: f64,
    /// Largura da Pílula com 3 IAs (spec 010); ausente vale `width + 80`.
    #[serde(
        default,
        rename = "widthThree",
        skip_serializing_if = "Option::is_none"
    )]
    pub width_three: Option<f64>,
}

impl Size {
    /// Largura da Pílula para `rows` IAs (spec 010, research.md R4).
    pub fn width_for(&self, rows: u8) -> f64 {
        let three = self.width_three.unwrap_or(self.width + 80.0);
        match rows {
            0..=2 => self.width,
            // Cada IA a mais cresce o que a terceira cresceu (v0.17.0).
            n => three + f64::from(n - 3) * (three - self.width),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Colors {
    pub background: String,
    pub text: String,
    pub border: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Font {
    pub family: String,
    pub size: f64,
    pub weight: f64,
}

/// Formato do arquivo, antes dos padrões. Campos desconhecidos são ignorados
/// pelo serde; tipo errado ou campo obrigatório ausente vira erro.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTheme {
    id: String,
    name: String,
    shape: Option<String>,
    shapes: Option<serde_json::Value>,
    size: Size,
    corner_radius: Option<f64>,
    colors: RawColors,
    border_width: Option<f64>,
    shadow: Option<Shadow>,
    font: RawFont,
    opacity: Option<f64>,
    show_icon: Option<bool>,
    usage: Option<serde_json::Value>,
    visibility: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct RawColors {
    background: String,
    text: String,
    border: Option<String>,
}

#[derive(Deserialize)]
struct RawFont {
    family: String,
    size: f64,
    weight: Option<f64>,
}

/// Motivo de um tema ser inválido. As mensagens não incluem o conteúdo do
/// arquivo, só o campo com problema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeError {
    TooLarge,
    NotJson,
    UnsupportedVersion,
    Format,
    Field(&'static str),
    IdMismatch,
    NotFound,
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemeError::TooLarge => write!(f, "arquivo maior que 64 KB"),
            ThemeError::NotJson => write!(f, "o arquivo não é JSON"),
            ThemeError::UnsupportedVersion => write!(f, "versão do formato não suportada"),
            ThemeError::Format => write!(f, "campo obrigatório ausente ou com tipo errado"),
            ThemeError::Field(campo) => write!(f, "valor inválido em {campo}"),
            ThemeError::IdMismatch => write!(f, "o id não corresponde ao nome do arquivo"),
            ThemeError::NotFound => write!(f, "arquivo não encontrado"),
        }
    }
}

fn in_range(value: f64, min: f64, max: f64) -> bool {
    value.is_finite() && value >= min && value <= max
}

fn check(ok: bool, field: &'static str) -> Result<(), ThemeError> {
    if ok {
        Ok(())
    } else {
        Err(ThemeError::Field(field))
    }
}

/// `id` válido: letras minúsculas, números e hífen, de 1 a 40 caracteres.
/// Também impede que o id vire um caminho fora da pasta de temas.
pub fn is_valid_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Lê e valida um tema a partir do texto do arquivo.
pub fn parse_and_validate(text: &str) -> Result<Theme, ThemeError> {
    if text.len() as u64 > MAX_THEME_BYTES {
        return Err(ThemeError::TooLarge);
    }
    // O Bloco de Notas e o PowerShell 5.1 costumam gravar UTF-8 com BOM.
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let value: serde_json::Value = serde_json::from_str(text).map_err(|_| ThemeError::NotJson)?;
    match value.get("formatVersion").and_then(|v| v.as_u64()) {
        Some(1) => {}
        Some(_) => return Err(ThemeError::UnsupportedVersion),
        None => return Err(ThemeError::Format),
    }
    let raw: RawTheme = serde_json::from_value(value).map_err(|_| ThemeError::Format)?;

    check(is_valid_id(&raw.id), "id")?;
    check((1..=60).contains(&raw.name.chars().count()), "name")?;
    let shape = match raw.shape.as_deref() {
        None => Shape::Pill,
        Some(id) => Shape::from_id(id).ok_or(ThemeError::Field("shape"))?,
    };
    check(in_range(raw.size.width, 80.0, 600.0), "size.width")?;
    check(in_range(raw.size.height, 20.0, 120.0), "size.height")?;
    check(raw.size.width >= raw.size.height, "size")?;
    if let Some(three) = raw.size.width_three {
        check(in_range(three, raw.size.width, 800.0), "size.widthThree")?;
    }

    let corner_radius = raw.corner_radius.unwrap_or(raw.size.height / 2.0);
    check(
        in_range(corner_radius, 0.0, raw.size.height / 2.0),
        "cornerRadius",
    )?;

    check(
        parse_color(&raw.colors.background).is_some(),
        "colors.background",
    )?;
    check(parse_color(&raw.colors.text).is_some(), "colors.text")?;
    let border = raw.colors.border.unwrap_or_else(|| "#00000000".to_string());
    check(parse_color(&border).is_some(), "colors.border")?;

    let border_width = raw.border_width.unwrap_or(0.0);
    check(in_range(border_width, 0.0, 4.0), "borderWidth")?;

    if let Some(shadow) = &raw.shadow {
        check(in_range(shadow.blur, 0.0, 24.0), "shadow.blur")?;
        check(in_range(shadow.x, -12.0, 12.0), "shadow.x")?;
        check(in_range(shadow.y, -12.0, 12.0), "shadow.y")?;
        check(parse_color(&shadow.color).is_some(), "shadow.color")?;
    }

    check(
        (1..=100).contains(&raw.font.family.chars().count()),
        "font.family",
    )?;
    check(in_range(raw.font.size, 9.0, 32.0), "font.size")?;
    let weight = raw.font.weight.unwrap_or(600.0);
    check(in_range(weight, 100.0, 900.0), "font.weight")?;

    let opacity = raw.opacity.unwrap_or(1.0);
    check(in_range(opacity, 0.2, 1.0), "opacity")?;

    let usage = match raw.usage {
        Some(value) => parse_usage(value)?,
        None => default_usage(),
    };
    let shapes = match raw.shapes {
        Some(value) => parse_shapes(value, raw.font.size, raw.size.height)?,
        None => parse_shapes(serde_json::json!({}), raw.font.size, raw.size.height)?,
    };
    let visibility = match raw.visibility {
        Some(value) => parse_visibility(value)?,
        None => ThemeVisibility::default(),
    };

    Ok(Theme {
        format_version: 1,
        id: raw.id,
        name: raw.name,
        shape,
        shapes,
        size: raw.size,
        corner_radius,
        colors: Colors {
            background: raw.colors.background,
            text: raw.colors.text,
            border,
        },
        border_width,
        shadow: raw.shadow,
        font: Font {
            family: raw.font.family,
            size: raw.font.size,
            weight,
        },
        opacity,
        show_icon: raw.show_icon.unwrap_or(true),
        usage,
        visibility,
    })
}

/// Valida a seção `shapes`, com as faixas e as regras cruzadas de
/// research.md R7 da spec 006: a forma precisa caber o anel e o texto.
///
/// Spec 015: o anel é o mesmo em todas as formas (60% da altura do tema) e
/// pode ter o anel da semana por fora (46/36 maior). No Furo, o percentual
/// fica dentro do anel na fonte do tema: o anel tem 3,2 × a fonte.
fn parse_shapes(
    value: serde_json::Value,
    font_size: f64,
    height: f64,
) -> Result<Shapes, ThemeError> {
    let s: Shapes = serde_json::from_value(value).map_err(|_| ThemeError::Format)?;
    let ring = height * 0.6;
    let with_week = |r: f64| r * 46.0 / 36.0;
    let c = s.card;
    check(in_range(c.width, 160.0, 600.0), "shapes.card.width")?;
    check(
        in_range(c.row_height, 20.0, 64.0) && c.row_height >= with_week(ring),
        "shapes.card.rowHeight",
    )?;
    check(in_range(c.padding, 0.0, 24.0), "shapes.card.padding")?;
    check(
        in_range(c.corner_radius, 0.0, 24.0)
            && c.corner_radius <= (c.row_height + 2.0 * c.padding) / 2.0,
        "shapes.card.cornerRadius",
    )?;
    let d = s.drop;
    check(
        in_range(d.width, 48.0, 300.0) && d.width >= font_size * 4.0,
        "shapes.drop.width",
    )?;
    check(
        in_range(d.width_two, d.width, 400.0),
        "shapes.drop.widthTwo",
    )?;
    if let Some(three) = d.width_three {
        check(
            in_range(three, d.width_two, 500.0),
            "shapes.drop.widthThree",
        )?;
    }
    check(
        in_range(d.shoulder_radius, 0.0, 24.0),
        "shapes.drop.shoulderRadius",
    )?;
    // Formas com partes (spec 010): cada parte cabe o anel.
    check(
        in_range(s.punch.size, 24.0, 120.0) && s.punch.size >= with_week(font_size * 3.2),
        "shapes.punch.size",
    )?;
    check(in_range(s.punch.gap, 2.0, 48.0), "shapes.punch.gap")?;
    check(
        in_range(s.split.size, 48.0, 300.0) && s.split.size >= font_size * 4.0,
        "shapes.split.size",
    )?;
    check(in_range(s.split.gap, 2.0, 48.0), "shapes.split.gap")?;
    check(
        in_range(s.liquid.size, 48.0, 300.0) && s.liquid.size >= font_size * 4.0,
        "shapes.liquid.size",
    )?;
    check(in_range(s.liquid.gap, 0.0, 24.0), "shapes.liquid.gap")?;
    check(
        in_range(d.height, 24.0, 120.0) && d.height - d.shoulder_radius >= ring.max(12.0),
        "shapes.drop.height",
    )?;
    Ok(s)
}

/// Valida a seção `visibility` (spec 004, contracts/theme-visibility.md).
fn parse_visibility(value: serde_json::Value) -> Result<ThemeVisibility, ThemeError> {
    let v: ThemeVisibility = serde_json::from_value(value).map_err(|_| ThemeError::Format)?;
    check(
        in_range(v.strip_thickness, 1.0, 8.0),
        "visibility.stripThickness",
    )?;
    check(in_range(v.strip_length, 0.2, 1.0), "visibility.stripLength")?;
    check(
        parse_color(&v.strip_border_color).is_some(),
        "visibility.stripBorderColor",
    )?;
    check(
        parse_color(&v.strip_color).is_some(),
        "visibility.stripColor",
    )?;
    check(v.reveal_delay_ms <= 1000, "visibility.revealDelayMs")?;
    check(
        (100..=5000).contains(&v.hide_delay_ms),
        "visibility.hideDelayMs",
    )?;
    check(
        in_range(v.snap_distance, 0.0, 96.0),
        "visibility.snapDistance",
    )?;
    check(v.effect_ms <= 1000, "visibility.effectMs")?;
    Ok(v)
}

/// Valida a seção `usage` (contracts/theme-usage.md).
fn parse_usage(value: serde_json::Value) -> Result<Usage, ThemeError> {
    let usage: Usage = serde_json::from_value(value).map_err(|_| ThemeError::Format)?;
    let c = &usage.colors;
    check(parse_color(&c.normal).is_some(), "usage.colors.normal")?;
    check(parse_color(&c.warning).is_some(), "usage.colors.warning")?;
    check(parse_color(&c.critical).is_some(), "usage.colors.critical")?;
    check(parse_color(&c.track).is_some(), "usage.colors.track")?;
    check(
        in_range(usage.stale_opacity, 0.2, 1.0),
        "usage.staleOpacity",
    )?;
    check(in_range(usage.warning_at, 1.0, 100.0), "usage.warningAt")?;
    check(in_range(usage.critical_at, 1.0, 100.0), "usage.criticalAt")?;
    check(usage.warning_at < usage.critical_at, "usage.warningAt")?;
    check(in_range(usage.ring_width, 1.0, 8.0), "usage.ringWidth")?;
    if let Some(s) = usage.disconnected_hide_seconds {
        check(in_range(s, 0.0, 3600.0), "usage.disconnectedHideSeconds")?;
    }
    let card = &usage.card;
    check(
        parse_color(&card.background).is_some(),
        "usage.card.background",
    )?;
    check(parse_color(&card.text).is_some(), "usage.card.text")?;
    check(parse_color(&card.muted).is_some(), "usage.card.muted")?;
    check(in_range(card.width, 200.0, 480.0), "usage.card.width")?;
    check(
        in_range(card.corner_radius, 0.0, 24.0),
        "usage.card.cornerRadius",
    )?;
    Ok(usage)
}

/// Seção `usage` do tema padrão, para temas que não a têm (spec 002).
fn default_usage() -> Usage {
    let value: serde_json::Value =
        serde_json::from_str(DEFAULT_THEME_JSON).expect("o tema padrão embutido é JSON");
    parse_usage(value["usage"].clone()).expect("a seção usage do tema padrão é válida")
}

/// Tema padrão embutido no executável; um teste garante que é válido.
pub fn default_theme() -> Theme {
    parse_and_validate(DEFAULT_THEME_JSON).expect("o tema padrão embutido é válido")
}

/// Cor `#RRGGBB` ou `#RRGGBBAA` em (r, g, b de 0 a 255; alfa de 0 a 1).
pub fn parse_color(text: &str) -> Option<[f64; 4]> {
    let hex = text.strip_prefix('#')?;
    if !(hex.len() == 6 || hex.len() == 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok().map(f64::from);
    let alpha = if hex.len() == 8 {
        byte(6)? / 255.0
    } else {
        1.0
    };
    Some([byte(0)?, byte(2)?, byte(4)?, alpha])
}

fn relative_luminance(rgb: [f64; 3]) -> f64 {
    let channel = |c: f64| {
        let c = c / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

/// Razão de contraste WCAG 2.1 entre duas cores opacas.
pub fn contrast_ratio(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (light, dark) = if la > lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

fn composite(top: [f64; 3], alpha: f64, under: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| top[i] * alpha + under[i] * (1.0 - alpha))
}

/// Contraste do tema no pior caso: o notch é transparente e pode estar sobre
/// qualquer coisa, então compõe o fundo sobre preto e sobre branco, compõe o
/// texto sobre cada resultado e fica com o menor (data-model.md, Tema).
/// Com `opacity` < 1 o navegador esmaece o elemento inteiro; compor o texto
/// sobre o fundo já esmaecido é uma aproximação que erra para o lado seguro
/// (dá contraste menor ou igual ao real).
pub fn theme_contrast(theme: &Theme) -> f64 {
    worst_contrast(&theme.colors.text, &theme.colors.background, theme.opacity)
}

/// Contraste no pior caso de uma cor sobre um fundo translúcido (mesma conta
/// de `theme_contrast`).
fn worst_contrast(foreground: &str, background: &str, opacity: f64) -> f64 {
    let bg = parse_color(background).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let fg = parse_color(foreground).unwrap_or([255.0, 255.0, 255.0, 1.0]);
    [[0.0; 3], [255.0; 3]]
        .into_iter()
        .map(|backdrop| {
            let behind = composite([bg[0], bg[1], bg[2]], bg[3] * opacity, backdrop);
            let front = composite([fg[0], fg[1], fg[2]], fg[3] * opacity, behind);
            contrast_ratio(front, behind)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Contraste mínimo de objetos gráficos (WCAG 1.4.11), usado no anel.
pub const MIN_GRAPHIC_CONTRAST: f64 = 3.0;

/// Contraste do percentual e do anel com a opacidade em repouso escolhida
/// (spec 004, FR-017, research.md R8): `true` quando algum fica abaixo do
/// mínimo (4,5:1 no texto, 3:1 no anel).
pub fn low_contrast_at(theme: &Theme, opacity: f64) -> bool {
    let text = worst_contrast(&theme.colors.text, &theme.colors.background, opacity);
    let u = &theme.usage;
    let ring_ok = [&u.colors.normal, &u.colors.warning, &u.colors.critical]
        .into_iter()
        .all(|c| worst_contrast(c, &theme.colors.background, opacity) >= MIN_GRAPHIC_CONTRAST);
    text < MIN_CONTRAST || !ring_ok
}

/// Textos do card contra o fundo do card (4,5:1); o card não usa a opacidade
/// do notch.
pub fn card_contrast_ok(theme: &Theme) -> bool {
    let u = &theme.usage;
    [&u.card.text, &u.card.muted]
        .into_iter()
        .all(|c| worst_contrast(c, &u.card.background, 1.0) >= MIN_CONTRAST)
}

/// Cores do anel contra o fundo do notch (3:1) e textos do card contra o
/// fundo do card (4,5:1) (contracts/theme-usage.md, Validação).
pub fn usage_contrast_ok(theme: &Theme) -> bool {
    let u = &theme.usage;
    let ring_ok = [&u.colors.normal, &u.colors.warning, &u.colors.critical]
        .into_iter()
        .all(|c| {
            worst_contrast(c, &theme.colors.background, theme.opacity) >= MIN_GRAPHIC_CONTRAST
        });
    let card_ok = [&u.card.text, &u.card.muted]
        .into_iter()
        .all(|c| worst_contrast(c, &u.card.background, 1.0) >= MIN_CONTRAST);
    ring_ok && card_ok
}

/// Aviso mostrado no menu da bandeja (contracts/tray-menu.md, itens 2a e 2b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeWarning {
    /// Com o motivo, para o menu dizer o que houve (sem o conteúdo do arquivo).
    ThemeInvalid(ThemeError),
    LowContrast,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoadedTheme {
    pub theme: Theme,
    pub warnings: Vec<ThemeWarning>,
}

fn read_user_theme(id: &str, themes_dir: &Path) -> Result<Theme, ThemeError> {
    if !is_valid_id(id) {
        return Err(ThemeError::NotFound);
    }
    let path = themes_dir.join(format!("{id}.json"));
    let meta = std::fs::metadata(&path).map_err(|_| ThemeError::NotFound)?;
    if meta.len() > MAX_THEME_BYTES {
        return Err(ThemeError::TooLarge);
    }
    let text = std::fs::read_to_string(&path).map_err(|_| ThemeError::NotJson)?;
    let theme = parse_and_validate(&text)?;
    if theme.id != id {
        return Err(ThemeError::IdMismatch);
    }
    Ok(theme)
}

/// Tema em uso: o ativo, se existir e for válido; senão o padrão, com aviso.
/// Só lê a pasta de temas, nunca grava (FR-014, FR-016).
pub fn load_active(active_id: &str, themes_dir: &Path) -> LoadedTheme {
    if active_id == DEFAULT_THEME_ID {
        return LoadedTheme {
            theme: default_theme(),
            warnings: vec![],
        };
    }
    match read_user_theme(active_id, themes_dir) {
        Ok(theme) => {
            let warnings = if theme_contrast(&theme) < MIN_CONTRAST || !usage_contrast_ok(&theme) {
                vec![ThemeWarning::LowContrast]
            } else {
                vec![]
            };
            LoadedTheme { theme, warnings }
        }
        Err(error) => {
            // Só o motivo, nunca o conteúdo do arquivo.
            eprintln!("AI Notch: tema \"{active_id}\" inválido ({error}); usando o padrão");
            LoadedTheme {
                theme: default_theme(),
                warnings: vec![ThemeWarning::ThemeInvalid(error)],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixtures() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/themes")
    }

    fn fixture(name: &str) -> String {
        std::fs::read_to_string(fixtures().join(name)).unwrap()
    }

    #[test]
    fn embedded_default_theme_is_valid_and_readable() {
        let theme = default_theme();
        assert_eq!(theme.id, DEFAULT_THEME_ID);
        assert!(theme_contrast(&theme) >= MIN_CONTRAST);
        assert!(usage_contrast_ok(&theme), "anel e card do padrão legíveis");
        assert_eq!(theme.usage.warning_at, 70.0);
        assert_eq!(theme.usage.critical_at, 90.0);
    }

    #[test]
    fn theme_without_usage_section_gets_the_default_one() {
        // Temas da spec 002 continuam válidos.
        let theme = parse_and_validate(&fixture("valido-azul.json")).unwrap();
        assert_eq!(theme.usage, default_theme().usage);
    }

    #[test]
    fn custom_usage_section_is_read() {
        let theme = parse_and_validate(&fixture("usage-valido.json")).unwrap();
        assert_eq!(theme.usage.warning_at, 60.0);
        assert_eq!(theme.usage.card.width, 320.0);
    }

    #[test]
    fn invalid_usage_section_makes_the_theme_invalid() {
        assert_eq!(
            parse_and_validate(&fixture("usage-faixas-invertidas.json")).err(),
            Some(ThemeError::Field("usage.warningAt"))
        );
        assert_eq!(
            parse_and_validate(&fixture("usage-cor-invalida.json")).err(),
            Some(ThemeError::Field("usage.colors.critical"))
        );
    }

    #[test]
    fn disconnected_hide_time_comes_from_the_theme() {
        // Ausente: 3 minutos (spec 011, FR-009).
        assert_eq!(default_theme().usage.disconnected_hide_ms(), 180_000);
        let with = |v: serde_json::Value| {
            let mut json: serde_json::Value = serde_json::from_str(DEFAULT_THEME_JSON).unwrap();
            json["usage"]["disconnectedHideSeconds"] = v;
            parse_and_validate(&json.to_string())
        };
        assert_eq!(
            with(serde_json::json!(0))
                .unwrap()
                .usage
                .disconnected_hide_ms(),
            0
        );
        assert_eq!(
            with(serde_json::json!(90.5))
                .unwrap()
                .usage
                .disconnected_hide_ms(),
            90_500
        );
        for bad in [serde_json::json!(-1), serde_json::json!(3601)] {
            assert_eq!(
                with(bad).err(),
                Some(ThemeError::Field("usage.disconnectedHideSeconds"))
            );
        }
    }

    #[test]
    fn theme_without_visibility_section_uses_the_defaults() {
        let theme = parse_and_validate(&fixture("valido-azul.json")).unwrap();
        assert_eq!(theme.visibility, ThemeVisibility::default());
        assert_eq!(default_theme().visibility, ThemeVisibility::default());
    }

    #[test]
    fn partial_visibility_section_keeps_defaults_for_missing_fields() {
        let theme = parse_and_validate(&fixture("visibilidade-valida.json")).unwrap();
        let v = &theme.visibility;
        assert_eq!(v.strip_thickness, 2.0);
        assert_eq!(v.reveal_delay_ms, 200);
        assert_eq!(v.effect, Effect::Slide);
        assert_eq!(v.hide_delay_ms, 600);
        assert_eq!(v.effect_ms, 320);
    }

    #[test]
    fn strip_fields_of_004b_have_defaults_and_ranges() {
        // Tema da v0.6.0, sem os campos novos: vale o padrão.
        let d = ThemeVisibility::default();
        assert_eq!(
            (d.strip_thickness, d.strip_length, d.effect_ms),
            (6.0, 0.5, 320)
        );
        assert_eq!(d.strip_border_color, "#FFFFFF66");
        // Tema real da v0.6.0, sem os campos novos.
        let old = parse_and_validate(&fixture("visibilidade-valida.json")).unwrap();
        assert_eq!(old.visibility.strip_length, 0.5);
        assert_eq!(old.visibility.strip_border_color, "#FFFFFF66");
        // O padrao.json traz os mesmos valores.
        assert_eq!(default_theme().visibility, d);
        let theme = parse_and_validate(&fixture("visibilidade-004b.json")).unwrap();
        assert_eq!(theme.visibility.strip_length, 0.4);
        assert_eq!(theme.visibility.strip_thickness, 8.0);
        assert_eq!(theme.visibility.strip_border_color, "#FFFFFF99");
        let with = |field: &str, value: serde_json::Value| {
            let mut v: serde_json::Value =
                serde_json::from_str(&fixture("visibilidade-004b.json")).unwrap();
            v["visibility"][field] = value;
            parse_and_validate(&v.to_string()).err()
        };
        assert_eq!(
            with("stripLength", serde_json::json!(0.1)),
            Some(ThemeError::Field("visibility.stripLength"))
        );
        assert_eq!(
            with("stripThickness", serde_json::json!(9)),
            Some(ThemeError::Field("visibility.stripThickness"))
        );
        assert_eq!(
            with("stripBorderColor", serde_json::json!("branco")),
            Some(ThemeError::Field("visibility.stripBorderColor"))
        );
    }

    #[test]
    fn invalid_visibility_section_makes_the_theme_invalid() {
        assert_eq!(
            parse_and_validate(&fixture("visibilidade-fora-da-faixa.json")).err(),
            Some(ThemeError::Field("visibility.hideDelayMs"))
        );
        assert_eq!(
            parse_and_validate(&fixture("visibilidade-efeito-desconhecido.json")).err(),
            Some(ThemeError::Format)
        );
    }

    #[test]
    fn low_rest_opacity_is_flagged_for_text_or_ring() {
        let theme = default_theme();
        assert!(!low_contrast_at(&theme, 1.0));
        assert!(low_contrast_at(&theme, 0.3));
        // Em algum ponto entre 30% e 100% o padrão passa a ser legível.
        let first_ok = (3..=10)
            .map(|t| t as f64 / 10.0)
            .find(|&o| !low_contrast_at(&theme, o))
            .unwrap();
        // Limiar do tema padrão: muda se as cores do tema mudarem.
        assert_eq!(first_ok, 0.9);
    }

    #[test]
    fn low_contrast_ring_or_card_is_flagged() {
        let theme = parse_and_validate(&fixture("usage-contraste-baixo.json")).unwrap();
        assert!(theme_contrast(&theme) >= MIN_CONTRAST);
        assert!(!usage_contrast_ok(&theme));
    }

    #[test]
    fn valid_fixture_gets_defaults_for_optional_fields() {
        let theme = parse_and_validate(&fixture("valido-azul.json")).unwrap();
        assert_eq!(theme.corner_radius, 20.0); // metade da altura
        assert_eq!(theme.border_width, 0.0);
        assert_eq!(theme.colors.border, "#00000000");
        assert_eq!(theme.font.weight, 600.0);
        assert_eq!(theme.opacity, 1.0);
        assert!(theme.show_icon);
        assert_eq!(theme.shadow, None);
    }

    #[test]
    fn invalid_fixtures_are_rejected_with_reason() {
        let cases = [
            ("sem-campo-obrigatorio.json", ThemeError::Format),
            ("cor-invalida.json", ThemeError::Field("colors.background")),
            ("fora-da-faixa.json", ThemeError::Field("size.width")),
            ("versao-futura.json", ThemeError::UnsupportedVersion),
            ("nao-e-json.txt", ThemeError::NotJson),
        ];
        for (name, expected) in cases {
            assert_eq!(
                parse_and_validate(&fixture(name)),
                Err(expected),
                "fixture {name}"
            );
        }
    }

    #[test]
    fn unknown_field_is_ignored() {
        let theme = parse_and_validate(&fixture("campo-desconhecido.json")).unwrap();
        assert_eq!(theme.id, "campo-desconhecido");
    }

    #[test]
    fn file_larger_than_64_kb_is_rejected() {
        let mut text = fixture("valido-azul.json");
        text.push_str(&" ".repeat(MAX_THEME_BYTES as usize));
        assert_eq!(parse_and_validate(&text), Err(ThemeError::TooLarge));
    }

    #[test]
    fn theme_without_shapes_takes_the_pill_and_the_default_measures() {
        let theme = parse_and_validate(&fixture("visibilidade-004b.json")).unwrap();
        assert_eq!(theme.shape, Shape::Pill);
        assert_eq!(theme.shapes, Shapes::default());
        let mut raw: serde_json::Value =
            serde_json::from_str(&fixture("visibilidade-004b.json")).unwrap();
        raw.as_object_mut().unwrap().remove("shape");
        let theme = parse_and_validate(&raw.to_string()).unwrap();
        assert_eq!(theme.shape, Shape::Pill, "sem o campo, vale a pílula");
    }

    #[test]
    fn card_and_drop_are_read_with_their_measures() {
        let theme = parse_and_validate(&fixture("formas-validas.json")).unwrap();
        assert_eq!(theme.shape, Shape::Card);
        assert_eq!(theme.shapes.card.row_height, 32.0);
        assert_eq!(theme.shapes.drop.width_two, 160.0);
        let drop =
            fixture("formas-validas.json").replace("\"shape\": \"card\"", "\"shape\": \"drop\"");
        assert_eq!(parse_and_validate(&drop).unwrap().shape, Shape::Drop);
    }

    #[test]
    fn new_shapes_are_read_with_their_measures_and_defaults() {
        for (id, shape) in [
            ("punch", Shape::Punch),
            ("split", Shape::Split),
            ("liquid", Shape::Liquid),
        ] {
            let text = fixture("formas-validas.json")
                .replace("\"shape\": \"card\"", &format!("\"shape\": \"{id}\""));
            assert_eq!(parse_and_validate(&text).unwrap().shape, shape);
        }
        let mut raw: serde_json::Value =
            serde_json::from_str(&fixture("visibilidade-004b.json")).unwrap();
        raw["shapes"] =
            serde_json::json!({ "split": { "gap": 20 }, "drop": { "widthThree": 240 } });
        raw["size"]["widthThree"] = serde_json::json!(360);
        let theme = parse_and_validate(&raw.to_string()).unwrap();
        assert_eq!(
            (theme.shapes.split.size, theme.shapes.split.gap),
            (104.0, 20.0)
        );
        assert_eq!(theme.shapes.punch, PunchShape::default());
        assert_eq!(theme.shapes.drop.body_for(3), 240.0);
        assert_eq!(theme.size.width_for(3), 360.0);
        // Tema antigo: a Gota com 3 cresce 1,7 vez o que cresce de 1 para 2.
        assert!((DropShape::default().body_for(3) - 247.2).abs() < 1e-9);
        raw["size"]["widthThree"] = serde_json::json!(100);
        assert_eq!(
            parse_and_validate(&raw.to_string()),
            Err(ThemeError::Field("size.widthThree"))
        );
    }

    #[test]
    fn unknown_shape_and_measures_out_of_range_invalidate_the_theme() {
        let star =
            fixture("formas-validas.json").replace("\"shape\": \"card\"", "\"shape\": \"star\"");
        assert_eq!(parse_and_validate(&star), Err(ThemeError::Field("shape")));
        assert_eq!(
            parse_and_validate(&fixture("formas-fora-da-faixa.json")),
            Err(ThemeError::Field("shapes.card.width"))
        );
        let cases = [
            (r#"{"card":{"rowHeight":19}}"#, "shapes.card.rowHeight"),
            (r#"{"card":{"padding":25}}"#, "shapes.card.padding"),
            (
                r#"{"card":{"cornerRadius":25}}"#,
                "shapes.card.cornerRadius",
            ),
            (r#"{"drop":{"width":47}}"#, "shapes.drop.width"),
            (r#"{"drop":{"widthTwo":90}}"#, "shapes.drop.widthTwo"),
            (r#"{"drop":{"widthThree":100}}"#, "shapes.drop.widthThree"),
            (r#"{"punch":{"size":20}}"#, "shapes.punch.size"),
            (r#"{"punch":{"gap":60}}"#, "shapes.punch.gap"),
            (r#"{"split":{"size":40}}"#, "shapes.split.size"),
            (r#"{"split":{"gap":1}}"#, "shapes.split.gap"),
            (r#"{"liquid":{"size":301}}"#, "shapes.liquid.size"),
            (r#"{"liquid":{"gap":25}}"#, "shapes.liquid.gap"),
            (
                r#"{"drop":{"shoulderRadius":25}}"#,
                "shapes.drop.shoulderRadius",
            ),
            (r#"{"drop":{"height":121}}"#, "shapes.drop.height"),
        ];
        for (shapes, field) in cases {
            let mut raw: serde_json::Value =
                serde_json::from_str(&fixture("visibilidade-004b.json")).unwrap();
            raw["shapes"] = serde_json::from_str(shapes).unwrap();
            assert_eq!(
                parse_and_validate(&raw.to_string()),
                Err(ThemeError::Field(field)),
                "{shapes}"
            );
        }
    }

    #[test]
    fn shape_too_small_for_the_ring_and_the_text_is_rejected() {
        // Fonte 14: anel de 22,4 px; gota de 30 com ombro de 10 só tem 20.
        assert_eq!(
            parse_and_validate(&fixture("formas-pequenas-demais.json")),
            Err(ThemeError::Field("shapes.drop.height"))
        );
        let mut raw: serde_json::Value =
            serde_json::from_str(&fixture("visibilidade-004b.json")).unwrap();
        raw["font"]["size"] = serde_json::json!(24);
        // Spec 015: o percentual do Furo (24 × 3,2 com o anel da semana,
        // 98 px) não cabe no furo padrão de 64 px.
        assert_eq!(
            parse_and_validate(&raw.to_string()),
            Err(ThemeError::Field("shapes.punch.size"))
        );
        raw["font"]["size"] = serde_json::json!(14);
        raw["size"]["height"] = serde_json::json!(60);
        // Anel de 36 px (60% da altura), 46 px com o da semana: não cabe na
        // linha padrão de 34 px do Cartão.
        assert_eq!(
            parse_and_validate(&raw.to_string()),
            Err(ThemeError::Field("shapes.card.rowHeight"))
        );
        raw["size"]["height"] = serde_json::json!(40);
        raw["font"]["size"] = serde_json::json!(15.6);
        raw["shapes"] = serde_json::json!({ "drop": { "width": 60 } });
        // Largura mínima de 4 × 15,6 = 62,4 px.
        assert_eq!(
            parse_and_validate(&raw.to_string()),
            Err(ThemeError::Field("shapes.drop.width"))
        );
    }

    #[test]
    fn default_theme_shapes_pass_the_cross_rules() {
        let theme = default_theme();
        assert_eq!(theme.shape, Shape::Pill);
        assert_eq!(theme.shapes, Shapes::default());
    }

    #[test]
    fn width_smaller_than_height_and_large_radius_are_rejected() {
        let base = fixture("valido-azul.json");
        let narrow = base
            .replace("\"width\": 240", "\"width\": 80")
            .replace("\"height\": 40", "\"height\": 100");
        assert_eq!(parse_and_validate(&narrow), Err(ThemeError::Field("size")));
        let radius = base.replace(
            "\"shape\": \"pill\",",
            "\"shape\": \"pill\", \"cornerRadius\": 21,",
        );
        assert_eq!(
            parse_and_validate(&radius),
            Err(ThemeError::Field("cornerRadius"))
        );
    }

    #[test]
    fn id_rule_blocks_paths_and_uppercase() {
        assert!(is_valid_id("meu-tema-2"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Azul"));
        assert!(!is_valid_id("../padrao"));
        assert!(!is_valid_id(&"a".repeat(41)));
    }

    #[test]
    fn colors_accept_rgb_and_rgba_only() {
        assert_eq!(parse_color("#FF0000"), Some([255.0, 0.0, 0.0, 1.0]));
        assert_eq!(
            parse_color("#00000080").map(|c| (c[3] * 100.0).round()),
            Some(50.0)
        );
        assert_eq!(parse_color("FF0000"), None);
        assert_eq!(parse_color("#F00"), None);
        assert_eq!(parse_color("#GG0000"), None);
    }

    #[test]
    fn wcag_contrast_matches_known_pairs() {
        let ratio = contrast_ratio([0.0; 3], [255.0; 3]);
        assert!((ratio - 21.0).abs() < 0.01);
        let gray = contrast_ratio([0x77 as f64; 3], [255.0; 3]);
        assert!((gray - 4.48).abs() < 0.01, "{gray}");
    }

    fn theme_with(background: &str, text: &str, opacity: f64) -> Theme {
        let mut theme = default_theme();
        theme.colors.background = background.into();
        theme.colors.text = text.into();
        theme.opacity = opacity;
        theme
    }

    #[test]
    fn translucent_background_uses_the_worst_backdrop() {
        // Fundo preto com 50% de alfa e texto branco: sobre preto o contraste é
        // 21:1; sobre branco o fundo vira cinza médio. Vale o menor.
        let theme = theme_with("#00000080", "#FFFFFF", 1.0);
        let gray = 255.0 * (1.0 - 128.0 / 255.0);
        let over_white = contrast_ratio([255.0; 3], [gray; 3]);
        assert!((theme_contrast(&theme) - over_white).abs() < 0.01);
        assert!(theme_contrast(&theme) < MIN_CONTRAST);
    }

    #[test]
    fn opacity_and_text_alpha_lower_the_contrast() {
        let solid = theme_contrast(&theme_with("#000000", "#FFFFFF", 1.0));
        let faded = theme_contrast(&theme_with("#000000", "#FFFFFF", 0.5));
        let text_alpha = theme_contrast(&theme_with("#000000", "#FFFFFF80", 1.0));
        assert!((solid - 21.0).abs() < 0.01);
        assert!(faded < solid);
        assert!(text_alpha < solid);
    }

    #[test]
    fn low_contrast_fixture_is_detected() {
        let theme = parse_and_validate(&fixture("contraste-baixo.json")).unwrap();
        assert!(theme_contrast(&theme) < MIN_CONTRAST);
    }

    // --- load_active (T006a) ---

    struct TempThemes(PathBuf);

    impl TempThemes {
        fn new(tag: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("ainotch-themes-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            TempThemes(dir)
        }

        fn copy(&self, fixture_name: &str, as_name: &str) {
            std::fs::copy(fixtures().join(fixture_name), self.0.join(as_name)).unwrap();
        }

        fn snapshot(&self) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
            let mut files: Vec<_> = std::fs::read_dir(&self.0)
                .unwrap()
                .map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name().to_string_lossy().into_owned(),
                        std::fs::read(e.path()).unwrap(),
                        e.metadata().unwrap().modified().unwrap(),
                    )
                })
                .collect();
            files.sort_by(|a, b| a.0.cmp(&b.0));
            files
        }
    }

    impl Drop for TempThemes {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn load_active_reads_valid_user_theme() {
        let dir = TempThemes::new("valido");
        dir.copy("valido-azul.json", "valido-azul.json");
        let loaded = load_active("valido-azul", &dir.0);
        assert_eq!(loaded.theme.id, "valido-azul");
        assert!(loaded.warnings.is_empty());
    }

    #[test]
    fn load_active_falls_back_when_theme_is_missing() {
        let dir = TempThemes::new("ausente");
        let loaded = load_active("nao-existe", &dir.0);
        assert_eq!(loaded.theme.id, DEFAULT_THEME_ID);
        assert_eq!(
            loaded.warnings,
            vec![ThemeWarning::ThemeInvalid(ThemeError::NotFound)]
        );
    }

    #[test]
    fn load_active_rejects_id_different_from_file_name() {
        let dir = TempThemes::new("id");
        dir.copy("valido-azul.json", "outro-nome.json");
        let loaded = load_active("outro-nome", &dir.0);
        assert_eq!(loaded.theme.id, DEFAULT_THEME_ID);
        assert_eq!(
            loaded.warnings,
            vec![ThemeWarning::ThemeInvalid(ThemeError::IdMismatch)]
        );
    }

    #[test]
    fn load_active_applies_low_contrast_theme_with_warning() {
        let dir = TempThemes::new("contraste");
        dir.copy("contraste-baixo.json", "contraste-baixo.json");
        let loaded = load_active("contraste-baixo", &dir.0);
        assert_eq!(loaded.theme.id, "contraste-baixo");
        assert_eq!(loaded.warnings, vec![ThemeWarning::LowContrast]);
    }

    #[test]
    fn load_active_falls_back_on_invalid_content_and_large_file() {
        let dir = TempThemes::new("invalido");
        dir.copy("cor-invalida.json", "cor-invalida.json");
        dir.copy("nao-e-json.txt", "nao-e-json.json");
        let mut big = fixture("valido-azul.json").replace("valido-azul", "grande");
        big.push_str(&" ".repeat(MAX_THEME_BYTES as usize));
        std::fs::write(dir.0.join("grande.json"), big).unwrap();
        let cases = [
            ("cor-invalida", ThemeError::Field("colors.background")),
            ("nao-e-json", ThemeError::NotJson),
            ("grande", ThemeError::TooLarge),
        ];
        for (id, error) in cases {
            let loaded = load_active(id, &dir.0);
            assert_eq!(loaded.theme.id, DEFAULT_THEME_ID, "{id}");
            assert_eq!(
                loaded.warnings,
                vec![ThemeWarning::ThemeInvalid(error)],
                "{id}"
            );
        }
    }

    #[test]
    fn theme_saved_with_bom_is_accepted() {
        assert!(fixture("com-bom.json").starts_with('\u{FEFF}'));
        assert_eq!(
            parse_and_validate(&fixture("com-bom.json")).unwrap().id,
            "com-bom"
        );
    }

    #[test]
    fn load_active_never_writes_to_the_themes_folder() {
        let dir = TempThemes::new("leitura");
        dir.copy("valido-azul.json", "valido-azul.json");
        dir.copy("cor-invalida.json", "cor-invalida.json");
        let before = dir.snapshot();
        for id in [
            "valido-azul",
            "cor-invalida",
            "nao-existe",
            DEFAULT_THEME_ID,
        ] {
            let _ = load_active(id, &dir.0);
        }
        assert_eq!(dir.snapshot(), before);
    }
}
