//! Medidas do notch (spec 002). O Rust é a única fonte do tamanho da janela e
//! do retângulo da pílula, para o CSS e a janela nunca divergirem (research.md R1).

use serde::Serialize;

use crate::theme::Theme;

/// Margem mínima em volta da pílula: é a alça para redimensionar pela borda.
pub const MIN_MARGIN: f64 = 6.0;
/// Espaço entre o topo da área útil e a pílula na posição padrão (px lógicos).
pub const TOP_GAP: f64 = 8.0;

/// Posição padrão do canto superior esquerdo da janela, em px físicos
/// (data-model.md, Decisão de posição, passo 1): pílula centralizada na
/// horizontal e 8 px lógicos abaixo do topo da área útil da tela principal.
/// A área útil já desconta a barra de tarefas, inclusive quando ela fica no topo.
pub fn default_window_origin(
    work_x: i32,
    work_y: i32,
    work_width: u32,
    window_width_px: f64,
    margin: f64,
    monitor_scale: f64,
) -> (i32, i32) {
    let x = work_x as f64 + (work_width as f64 - window_width_px) / 2.0;
    let y = work_y as f64 + (TOP_GAP - margin) * monitor_scale;
    (x.round() as i32, y.round() as i32)
}

/// Retângulo da pílula com o raio dos cantos já escalado.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pill {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct WindowSize {
    pub width: f64,
    pub height: f64,
}

/// Medidas em px lógicos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub window_size: WindowSize,
    pub pill: Pill,
    pub margin: f64,
}

/// Margem = maior entre 6 px e o alcance da sombra (desfoque + deslocamento).
/// A sombra não muda com a escala (contracts/theme-format.md, Mapeamento).
pub fn margin(theme: &Theme) -> f64 {
    let reach = theme
        .shadow
        .as_ref()
        .map(|s| s.blur + s.x.abs().max(s.y.abs()))
        .unwrap_or(0.0);
    MIN_MARGIN.max(reach).ceil()
}

/// Pílula escalada no meio da janela, com a margem de cada lado.
pub fn layout(theme: &Theme, scale: f64) -> Layout {
    let margin = margin(theme);
    let width = (theme.size.width * scale).round();
    let height = (theme.size.height * scale).round();
    Layout {
        window_size: WindowSize {
            width: width + 2.0 * margin,
            height: height + 2.0 * margin,
        },
        pill: Pill {
            x: margin,
            y: margin,
            width,
            height,
            radius: (theme.corner_radius * scale).min(height / 2.0),
        },
        margin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Shadow, default_theme};

    #[test]
    fn default_origin_centers_the_pill_below_the_top_of_the_work_area() {
        // Janela de 220 px com margem 10: a pílula começa 8 px abaixo do topo.
        assert_eq!(
            default_window_origin(0, 0, 1920, 220.0, 10.0, 1.0),
            (850, -2)
        );
        // Barra de tarefas no topo: a área útil começa em y = 48.
        assert_eq!(
            default_window_origin(0, 48, 1920, 220.0, 10.0, 1.0),
            (850, 46)
        );
        // Monitor a 150%: tamanho e espaços em px físicos.
        assert_eq!(
            default_window_origin(0, 0, 2880, 330.0, 10.0, 1.5),
            (1275, -3)
        );
        // Tela principal à direita de um monitor secundário.
        assert_eq!(
            default_window_origin(1920, 0, 1920, 220.0, 6.0, 1.0),
            (2770, 2)
        );
    }

    #[test]
    fn default_theme_margin_covers_the_shadow() {
        // Padrão: blur 8 + deslocamento 2 = 10 px, maior que os 6 px mínimos.
        let layout = layout(&default_theme(), 1.0);
        assert_eq!(layout.margin, 10.0);
        assert_eq!(
            layout.pill,
            Pill {
                x: 10.0,
                y: 10.0,
                width: 200.0,
                height: 36.0,
                radius: 18.0
            }
        );
        assert_eq!(
            layout.window_size,
            WindowSize {
                width: 220.0,
                height: 56.0
            }
        );
    }

    #[test]
    fn without_shadow_the_margin_is_the_minimum() {
        let mut theme = default_theme();
        theme.shadow = None;
        assert_eq!(margin(&theme), MIN_MARGIN);
    }

    #[test]
    fn negative_offset_counts_and_fractions_round_up() {
        let mut theme = default_theme();
        theme.shadow = Some(Shadow {
            x: -3.0,
            y: 1.0,
            blur: 4.5,
            color: "#000000".into(),
        });
        assert_eq!(margin(&theme), 8.0);
    }

    #[test]
    fn scale_changes_the_pill_but_not_the_margin() {
        let layout = layout(&default_theme(), 1.5);
        assert_eq!(layout.pill.width, 300.0);
        assert_eq!(layout.pill.height, 54.0);
        assert_eq!(layout.pill.radius, 27.0);
        assert_eq!(layout.margin, 10.0);
        assert_eq!(layout.window_size.width, 320.0);
    }
}
