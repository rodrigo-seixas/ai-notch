//! Medidas do notch (spec 002). O Rust é a única fonte do tamanho da janela e
//! do retângulo da pílula, para o CSS e a janela nunca divergirem (research.md R1).

use serde::Serialize;

use crate::preferences::{Edge, MAX_SCALE, MIN_SCALE, MonitorRect, Position};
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
    /// Espaço acima da pílula para o card abrir sem mover a janela, com o
    /// notch na borda de baixo (spec 004, research.md R2); 0 nas outras.
    pub reserve_above: f64,
}

/// Espaço reservado acima da pílula na borda de baixo, em px lógicos na
/// escala 1: o card mais alto do tema padrão (4 janelas) mais a folga.
pub const CARD_RESERVE: f64 = 320.0;

/// Como `layout`, com a reserva para o card quando o notch está na base.
pub fn layout_for(theme: &Theme, scale: f64, edge: Edge) -> Layout {
    let mut l = layout(theme, scale);
    if edge == Edge::Bottom {
        let reserve = (CARD_RESERVE * scale).ceil();
        l.reserve_above = reserve;
        l.pill.y += reserve;
        l.window_size.height += reserve;
    }
    l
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
        reserve_above: 0.0,
    }
}

/// Um monitor como o Windows informa, em px físicos.
#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub name: Option<String>,
    /// Retângulo inteiro do monitor; identifica o monitor quando o nome muda.
    pub rect: MonitorRect,
    /// Área útil: o monitor menos a barra de tarefas.
    pub work: MonitorRect,
    /// Escala de exibição do Windows (1,0 = 100%).
    pub scale: f64,
}

/// Tamanho físico da janela num monitor com a escala dada.
pub fn physical_window_size(layout: &Layout, monitor_scale: f64) -> (f64, f64) {
    (
        layout.window_size.width * monitor_scale,
        layout.window_size.height * monitor_scale,
    )
}

fn clamp_axis(pill_start: f64, pill_len: f64, area_start: f64, area_len: f64) -> f64 {
    let max = area_start + area_len - pill_len;
    if max < area_start {
        area_start
    } else {
        pill_start.clamp(area_start, max)
    }
}

/// Ajusta o canto da janela para a pílula ficar inteira na área útil do
/// monitor (FR-007). A margem transparente pode ficar para fora.
pub fn clamp_origin(origin: (f64, f64), layout: &Layout, monitor: &MonitorInfo) -> (i32, i32) {
    let s = monitor.scale;
    let (dx, dy) = (layout.pill.x * s, layout.pill.y * s);
    let (pill_w, pill_h) = (layout.pill.width * s, layout.pill.height * s);
    let w = &monitor.work;
    let x = clamp_axis(origin.0 + dx, pill_w, w.x as f64, w.width as f64) - dx;
    let y = clamp_axis(origin.1 + dy, pill_h, w.y as f64, w.height as f64) - dy;
    (x.round() as i32, y.round() as i32)
}

/// Centro da pílula dentro da janela, em px físicos. Todo o posicionamento
/// conta com a pílula, não com o centro da janela (spec 004, research.md R2).
pub fn pill_center(layout: &Layout, monitor_scale: f64) -> (f64, f64) {
    (
        (layout.pill.x + layout.pill.width / 2.0) * monitor_scale,
        (layout.pill.y + layout.pill.height / 2.0) * monitor_scale,
    )
}

/// Monitor salvo: primeiro pelo nome; se o nome mudou, pelo mesmo retângulo.
pub fn find_saved_monitor(position: &Position, monitors: &[MonitorInfo]) -> Option<usize> {
    position
        .monitor_name
        .as_ref()
        .and_then(|name| monitors.iter().position(|m| m.name.as_ref() == Some(name)))
        .or_else(|| {
            monitors
                .iter()
                .position(|m| m.rect == position.monitor_rect)
        })
}

/// Onde a janela abre (data-model.md, Decisão de posição): na posição salva,
/// como fração da área útil do monitor salvo, ou no padrão da tela principal.
pub fn decide_origin(
    saved: Option<&Position>,
    monitors: &[MonitorInfo],
    primary: usize,
    layout: &Layout,
) -> Option<(i32, i32)> {
    let found = saved.and_then(|p| find_saved_monitor(p, monitors).map(|i| (p, i)));
    match found {
        Some((position, index)) => {
            let m = &monitors[index];
            let (pcx, pcy) = pill_center(layout, m.scale);
            let cx = m.work.x as f64 + position.fx.clamp(0.0, 1.0) * m.work.width as f64;
            let cy = m.work.y as f64 + position.fy.clamp(0.0, 1.0) * m.work.height as f64;
            Some(clamp_origin((cx - pcx, cy - pcy), layout, m))
        }
        None => {
            let m = monitors.get(primary).or_else(|| monitors.first())?;
            let (win_w, _) = physical_window_size(layout, m.scale);
            Some(default_window_origin(
                m.work.x,
                m.work.y,
                m.work.width,
                win_w,
                layout.margin,
                m.scale,
            ))
        }
    }
}

fn distance_to_rect(px: f64, py: f64, r: &MonitorRect) -> f64 {
    let dx = (r.x as f64 - px)
        .max(px - (r.x as f64 + r.width as f64))
        .max(0.0);
    let dy = (r.y as f64 - py)
        .max(py - (r.y as f64 + r.height as f64))
        .max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// Monitor que contém o ponto ou, se nenhum contém, o mais próximo.
pub fn monitor_for_point(px: f64, py: f64, monitors: &[MonitorInfo]) -> Option<usize> {
    (0..monitors.len()).min_by(|&a, &b| {
        distance_to_rect(px, py, &monitors[a].rect).total_cmp(&distance_to_rect(
            px,
            py,
            &monitors[b].rect,
        ))
    })
}

/// Depois de um arraste: ajusta a janela para dentro do monitor onde está o
/// centro (ou do mais próximo) e devolve o canto corrigido e a posição a salvar.
pub fn settle_after_move(
    origin: (i32, i32),
    layout: &Layout,
    monitors: &[MonitorInfo],
) -> Option<((i32, i32), Position)> {
    // Escala de partida: a do monitor sob o canto, só para achar o centro.
    let first = monitor_for_point(origin.0 as f64, origin.1 as f64, monitors)?;
    let (c0x, c0y) = pill_center(layout, monitors[first].scale);
    let center = (origin.0 as f64 + c0x, origin.1 as f64 + c0y);
    let index = monitor_for_point(center.0, center.1, monitors)?;
    let m = &monitors[index];
    let (pcx, pcy) = pill_center(layout, m.scale);
    let clamped = clamp_origin((center.0 - pcx, center.1 - pcy), layout, m);
    Some((clamped, position_for(clamped, layout, m)))
}

/// Posição a salvar: centro da pílula como fração da área útil. Sem a
/// reserva da base, é o mesmo centro da janela de antes da spec 004.
fn position_for(origin: (i32, i32), layout: &Layout, m: &MonitorInfo) -> Position {
    let (pcx, pcy) = pill_center(layout, m.scale);
    let cx = origin.0 as f64 + pcx;
    let cy = origin.1 as f64 + pcy;
    Position {
        monitor_name: m.name.clone(),
        monitor_rect: m.rect,
        fx: ((cx - m.work.x as f64) / m.work.width.max(1) as f64).clamp(0.0, 1.0),
        fy: ((cy - m.work.y as f64) / m.work.height.max(1) as f64).clamp(0.0, 1.0),
    }
}

/// Resultado do fim de um arraste com as bordas (spec 004, história 2).
#[derive(Debug, Clone, PartialEq)]
pub struct Settled {
    pub origin: (i32, i32),
    pub position: Position,
    pub edge: Edge,
}

/// Borda escolhida ao soltar (FR-008 a FR-010): a até `snap` px lógicos (na
/// escala do monitor) do topo ou da base da área útil, encosta; no modo
/// escondido, sempre a mais próxima.
pub fn choose_edge(
    pill_top: f64,
    pill_h: f64,
    work: &MonitorRect,
    snap_px: f64,
    hover: bool,
) -> Edge {
    let to_top = pill_top - work.y as f64;
    let to_bottom = (work.y as f64 + work.height as f64) - (pill_top + pill_h);
    if hover {
        if to_bottom < to_top {
            Edge::Bottom
        } else {
            Edge::Top
        }
    } else if to_top <= snap_px && to_top <= to_bottom {
        Edge::Top
    } else if to_bottom <= snap_px {
        Edge::Bottom
    } else {
        Edge::Free
    }
}

/// Canto da janela com a pílula encostada na borda (a margem e a reserva
/// ficam fora da área útil ou acima da pílula).
pub fn origin_at_edge(
    pill_left: f64,
    pill_top: f64,
    layout: &Layout,
    m: &MonitorInfo,
    edge: Edge,
) -> (i32, i32) {
    let s = m.scale;
    let ph = layout.pill.height * s;
    let top = match edge {
        Edge::Top => m.work.y as f64,
        Edge::Bottom => m.work.y as f64 + m.work.height as f64 - ph,
        Edge::Free => pill_top,
    };
    (
        (pill_left - layout.pill.x * s).round() as i32,
        (top - layout.pill.y * s).round() as i32,
    )
}

/// Fim do arraste com as bordas: ajusta para dentro do monitor, escolhe a
/// borda e devolve o canto da janela já no layout da borda nova (com ou sem a
/// reserva da base), sem a pílula sair do lugar (research.md R2, R7).
pub fn settle_with_edge(
    origin: (i32, i32),
    current: &Layout,
    layout_of: impl Fn(Edge) -> Layout,
    monitors: &[MonitorInfo],
    snap_distance: f64,
    hover: bool,
) -> Option<Settled> {
    let (clamped, position) = settle_after_move(origin, current, monitors)?;
    let m = monitors.iter().find(|m| m.rect == position.monitor_rect)?;
    let s = m.scale;
    let pill_left = clamped.0 as f64 + current.pill.x * s;
    let pill_top = clamped.1 as f64 + current.pill.y * s;
    let edge = choose_edge(
        pill_top,
        current.pill.height * s,
        &m.work,
        snap_distance * s,
        hover,
    );
    let next = layout_of(edge);
    let origin = origin_at_edge(pill_left, pill_top, &next, m, edge);
    Some(Settled {
        origin,
        position: position_for(origin, &next, m),
        edge,
    })
}

/// Ao abrir o app: com a borda salva, a pílula volta encostada nela, mesmo
/// que a barra de tarefas tenha mudado de tamanho (research.md R7).
pub fn place_at_edge(
    origin: (i32, i32),
    layout: &Layout,
    monitors: &[MonitorInfo],
    edge: Edge,
) -> (i32, i32) {
    if edge == Edge::Free {
        return origin;
    }
    // Como em `settle_after_move`: a escala do monitor sob o canto dá o
    // centro da pílula, que decide o monitor (a reserva da base é alta).
    let Some(first) = monitor_for_point(origin.0 as f64, origin.1 as f64, monitors) else {
        return origin;
    };
    let (pcx, pcy) = pill_center(layout, monitors[first].scale);
    let guess = monitor_for_point(origin.0 as f64 + pcx, origin.1 as f64 + pcy, monitors);
    let Some(m) = guess.map(|i| &monitors[i]) else {
        return origin;
    };
    let s = m.scale;
    let pill_left = origin.0 as f64 + layout.pill.x * s;
    origin_at_edge(pill_left, 0.0, layout, m, edge)
}

/// Borda ao reabrir: se o monitor salvo sumiu, o notch vai para o topo do
/// principal, como na spec 002 (caso de borda da spec 004).
pub fn edge_after_reopen(saved: Option<&Position>, monitors: &[MonitorInfo], edge: Edge) -> Edge {
    let missing = saved.is_some_and(|p| find_saved_monitor(p, monitors).is_none());
    if missing && edge == Edge::Bottom {
        Edge::Top
    } else {
        edge
    }
}

/// Troca de tamanho mantendo o centro da pílula na tela.
pub fn keep_pill_center(
    origin: (i32, i32),
    old: &Layout,
    new: &Layout,
    monitor_scale: f64,
) -> (f64, f64) {
    let (ox, oy) = pill_center(old, monitor_scale);
    let (nx, ny) = pill_center(new, monitor_scale);
    (origin.0 as f64 + ox - nx, origin.1 as f64 + oy - ny)
}

/// Altura da região do traço, em px físicos em qualquer escala (spec 004b,
/// research.md R1): cliques a partir de 9 px da borda chegam ao app de baixo.
pub const STRIP_REGION_PX: i32 = 8;

/// Retângulo em px físicos, relativo ao canto da janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Região do traço: `length` × a largura da pílula, centralizada, e os
/// `STRIP_REGION_PX` físicos junto da borda (os primeiros no topo, os últimos
/// na base). A mesma conta do `--notch-strip-width` do frontend
/// (tests/fixtures/strip-width-cases.json).
pub fn strip_region(layout: &Layout, monitor_scale: f64, edge: Edge, length: f64) -> RegionRect {
    let s = monitor_scale;
    let center = (layout.pill.x + layout.pill.width / 2.0) * s;
    let half = layout.pill.width * length / 2.0 * s;
    let x = (center - half).round() as i32;
    let right = (center + half).round() as i32;
    let y = match edge {
        Edge::Bottom => ((layout.pill.y + layout.pill.height) * s).round() as i32 - STRIP_REGION_PX,
        _ => (layout.pill.y * s).round() as i32,
    };
    RegionRect {
        x,
        y,
        width: right - x,
        height: STRIP_REGION_PX,
    }
}

/// Pílula com a margem (para a sombra), sem a reserva acima: com o notch à
/// mostra na base, a reserva transparente não segura cliques.
fn pill_with_margin(layout: &Layout, monitor_scale: f64) -> RegionRect {
    let s = monitor_scale;
    let y = ((layout.pill.y - layout.margin) * s).round() as i32;
    RegionRect {
        x: 0,
        y,
        width: (layout.window_size.width * s).ceil() as i32,
        height: (layout.window_size.height * s).ceil() as i32 - y,
    }
}

/// Região da janela (spec 004, research.md R1): só o traço com o notch
/// escondido; `None` (a janela inteira) no resto.
pub fn region_for(
    layout: &Layout,
    monitor_scale: f64,
    hover_mode: bool,
    revealed: bool,
    card_open: bool,
    edge: Edge,
    strip_length: f64,
) -> Option<RegionRect> {
    if card_open {
        None
    } else if hover_mode && !revealed {
        Some(strip_region(layout, monitor_scale, edge, strip_length))
    } else if layout.reserve_above > 0.0 {
        Some(pill_with_margin(layout, monitor_scale))
    } else {
        None
    }
}

/// Escala do notch dentro de 50% a 200%, arredondada a 0,01 (FR-010).
pub fn clamp_scale(scale: f64) -> f64 {
    if !scale.is_finite() {
        return 1.0;
    }
    (scale.clamp(MIN_SCALE, MAX_SCALE) * 100.0).round() / 100.0
}

/// Um passo de 10% pelo menu, contado em décimos para não acumular erro de
/// arredondamento (1,0 → 1,1 → 1,2).
pub fn step_scale(scale: f64, steps: i32) -> f64 {
    let tenths = (clamp_scale(scale) * 10.0).round() as i32 + steps;
    clamp_scale(tenths as f64 / 10.0)
}

/// Espaço entre a pílula e o card de detalhes (px lógicos).
pub const CARD_GAP: f64 = 6.0;

/// Lado do card em relação à pílula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CardSide {
    Below,
    Above,
}

/// Retângulo do card dentro da janela, em px lógicos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct CardRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub side: CardSide,
}

/// Janela ampliada para o card (spec 003, research.md R5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardPlacement {
    /// Novo canto da janela, em px físicos.
    pub origin: (i32, i32),
    /// Novo tamanho da janela, em px lógicos.
    pub window_size: WindowSize,
    /// Onde a pílula fica dentro da janela ampliada (px lógicos).
    pub pill_x: f64,
    pub pill_y: f64,
    pub card: CardRect,
}

/// Decide onde o card abre (FR-015). A pílula não se move na tela.
///
/// Para não haver quadro fantasma (o Windows move a janela um quadro antes de
/// a página redesenhar a pílula no novo lugar), a janela só cresce para baixo:
/// o canto de cima e a esquerda ficam onde estavam. Por isso o card nunca é
/// mais largo que a janela fechada (nem que a parte dela visível no monitor) e
/// fica centralizado sob a pílula. Só quando não cabe embaixo e cabe em cima o
/// card abre acima e a janela precisa subir (research.md R11).
pub fn card_placement(
    closed_origin: (i32, i32),
    layout: &Layout,
    monitor_scale: f64,
    card_width: f64,
    card_height: f64,
    work: &MonitorRect,
) -> CardPlacement {
    let s = monitor_scale;
    let (ox, oy) = (closed_origin.0 as f64, closed_origin.1 as f64);
    let (closed_w, closed_h) = physical_window_size(layout, s);
    let pill_left = ox + layout.pill.x * s;
    let pill_top = oy + layout.pill.y * s;
    let (pw, ph) = (layout.pill.width * s, layout.pill.height * s);
    let (wx, wy) = (work.x as f64, work.y as f64);
    let (wr, wb) = (wx + work.width as f64, wy + work.height as f64);

    // Faixa horizontal disponível: a janela fechada, cortada pelo monitor.
    let band_left = ox.max(wx);
    let band_right = (ox + closed_w).min(wr).max(band_left + pw);
    let cw = (card_width * s).min(band_right - band_left);
    let (ch, gap) = (card_height * s, CARD_GAP * s);

    let card_x = clamp_axis(
        pill_left + pw / 2.0 - cw / 2.0,
        cw,
        band_left,
        band_right - band_left,
    );
    let below = pill_top + ph + gap;
    let above = pill_top - gap - ch;
    let (card_y, side) = if below + ch <= wb || above < wy {
        (below, CardSide::Below)
    } else {
        (above, CardSide::Above)
    };

    let left = ox;
    let top = oy.min(card_y).round();
    let bottom = (oy + closed_h).max(card_y + ch);
    let width = closed_w / s;
    CardPlacement {
        origin: (left as i32, top as i32),
        window_size: WindowSize {
            width,
            height: ((bottom - top) / s).ceil(),
        },
        pill_x: layout.pill.x,
        pill_y: (oy - top) / s + layout.pill.y,
        card: CardRect {
            x: (card_x - left) / s,
            y: (card_y - top) / s,
            width: cw / s,
            height: card_height,
            side,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Shadow, Theme, default_theme};

    /// Tema com as medidas fixas dos testes de geometria (200×36, raio 18,
    /// sombra do padrão), para eles não mudarem quando o tema padrão muda.
    fn test_theme() -> Theme {
        let mut theme = default_theme();
        theme.size.width = 200.0;
        theme.size.height = 36.0;
        theme.corner_radius = 18.0;
        theme
    }

    #[test]
    fn default_theme_is_the_old_120_percent() {
        // O 100% novo é o 120% de até a v0.5.0 (pedido do Rodrigo, 28/12/2026).
        let layout = layout(&default_theme(), 1.0);
        assert_eq!((layout.pill.width, layout.pill.height), (240.0, 43.0));
        assert_eq!(layout.pill.radius, 21.5);
        assert_eq!(layout.margin, 10.0);
    }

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
        let layout = layout(&test_theme(), 1.0);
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
        let mut theme = test_theme();
        theme.shadow = None;
        assert_eq!(margin(&theme), MIN_MARGIN);
    }

    #[test]
    fn negative_offset_counts_and_fractions_round_up() {
        let mut theme = test_theme();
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
        let layout = layout(&test_theme(), 1.5);
        assert_eq!(layout.pill.width, 300.0);
        assert_eq!(layout.pill.height, 54.0);
        assert_eq!(layout.pill.radius, 27.0);
        assert_eq!(layout.margin, 10.0);
        assert_eq!(layout.window_size.width, 320.0);
    }

    fn rect(x: i32, y: i32, width: u32, height: u32) -> MonitorRect {
        MonitorRect {
            x,
            y,
            width,
            height,
        }
    }

    /// Tela principal 1920x1080 a 100% (barra embaixo, 48 px) e, à direita,
    /// um monitor 2560x1440 a 150%.
    fn monitors() -> Vec<MonitorInfo> {
        vec![
            MonitorInfo {
                name: Some("\\\\.\\DISPLAY1".into()),
                rect: rect(0, 0, 1920, 1080),
                work: rect(0, 0, 1920, 1032),
                scale: 1.0,
            },
            MonitorInfo {
                name: Some("\\\\.\\DISPLAY2".into()),
                rect: rect(1920, 0, 2560, 1440),
                work: rect(1920, 0, 2560, 1392),
                scale: 1.5,
            },
        ]
    }

    fn saved(name: &str, r: MonitorRect, fx: f64, fy: f64) -> Position {
        Position {
            monitor_name: Some(name.into()),
            monitor_rect: r,
            fx,
            fy,
        }
    }

    fn base_layout() -> Layout {
        layout(&test_theme(), 1.0)
    }

    #[test]
    fn saved_monitor_found_by_name() {
        let ms = monitors();
        let p = saved("\\\\.\\DISPLAY2", rect(1920, 0, 2560, 1440), 0.5, 0.5);
        // Centro = (1920 + 1280, 696); janela 220x56 a 150% = 330x84.
        assert_eq!(
            decide_origin(Some(&p), &ms, 0, &base_layout()),
            Some((3035, 654))
        );
    }

    #[test]
    fn renamed_monitor_found_by_rect() {
        let ms = monitors();
        let p = saved("outro-nome", rect(1920, 0, 2560, 1440), 0.5, 0.5);
        assert_eq!(find_saved_monitor(&p, &ms), Some(1));
    }

    #[test]
    fn missing_monitor_falls_back_to_default() {
        let ms = monitors();
        let p = saved("sumiu", rect(5000, 0, 800, 600), 0.5, 0.5);
        assert_eq!(
            decide_origin(Some(&p), &ms, 0, &base_layout()),
            decide_origin(None, &ms, 0, &base_layout())
        );
        assert_eq!(decide_origin(None, &ms, 0, &base_layout()), Some((850, -2)));
    }

    #[test]
    fn fraction_survives_a_resolution_change() {
        let p = saved("\\\\.\\DISPLAY1", rect(0, 0, 1920, 1080), 0.25, 0.5);
        let mut ms = monitors();
        ms[0].rect = rect(0, 0, 1280, 720);
        ms[0].work = rect(0, 0, 1280, 672);
        // Centro em 25% da largura nova: x = 320; janela 220 → canto 210.
        let (x, y) = decide_origin(Some(&p), &ms, 0, &base_layout()).unwrap();
        assert_eq!((x, y), (210, 308));
    }

    fn settle(origin: (i32, i32), current: &Layout, ms: &[MonitorInfo], hover: bool) -> Settled {
        settle_with_edge(
            origin,
            current,
            |e| layout_for(&test_theme(), 1.0, e),
            ms,
            24.0,
            hover,
        )
        .unwrap()
    }

    #[test]
    fn hidden_mode_snaps_the_pill_to_the_nearest_edge() {
        let ms = monitors();
        let l = base_layout();
        // Solto na metade de cima da tela principal: x fica, encosta no topo.
        let up = settle((500, 400), &l, &ms, true);
        assert_eq!(up.edge, Edge::Top);
        assert_eq!(up.origin, (500, -10));
        // Reabrir com a posição salva volta ao mesmo lugar.
        assert_eq!(
            decide_origin(Some(&up.position), &ms, 0, &l),
            Some(up.origin)
        );
        // Metade de baixo: encosta na base da área útil, acima da barra.
        let down = settle((500, 700), &l, &ms, true);
        assert_eq!(down.edge, Edge::Bottom);
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom);
        assert_eq!(down.origin.1 as f64 + bl.pill.y + bl.pill.height, 1032.0);
        assert_eq!(down.origin.0, 500);
        // No monitor a 150%, a margem conta em px físicos.
        assert_eq!(settle((2500, 600), &l, &ms, true).origin.1, -15);
    }

    #[test]
    fn always_mode_snaps_only_near_an_edge() {
        let ms = monitors();
        let l = base_layout();
        // Pílula a 20 px do topo (canto -10 + margem 10 = 0... +20): encosta.
        assert_eq!(settle((500, 10), &l, &ms, false).edge, Edge::Top);
        // Longe das bordas: fica onde foi solta (FR-009).
        let free = settle((500, 400), &l, &ms, false);
        assert_eq!(free.edge, Edge::Free);
        assert_eq!(free.origin, (500, 400));
        // A 20 px da base: encosta na base.
        let near_bottom = 1032 - 20 - 36 - 10;
        assert_eq!(
            settle((500, near_bottom), &l, &ms, false).edge,
            Edge::Bottom
        );
        // A 30 px: solta.
        assert_eq!(
            settle((500, near_bottom - 10), &l, &ms, false).edge,
            Edge::Free
        );
    }

    #[test]
    fn edges_respect_a_taskbar_at_the_top() {
        let mut ms = monitors();
        ms[0].work = rect(0, 48, 1920, 1032);
        assert_eq!(
            settle((500, 400), &base_layout(), &ms, true).origin.1 + 10,
            48
        );
    }

    #[test]
    fn shared_edge_sticks_to_the_monitor_where_it_was_dropped() {
        // Um monitor em cima do outro: a base do de cima encosta no topo do outro.
        let ms = vec![
            MonitorInfo {
                name: Some("cima".into()),
                rect: rect(0, 0, 1920, 1080),
                work: rect(0, 0, 1920, 1080),
                scale: 1.0,
            },
            MonitorInfo {
                name: Some("baixo".into()),
                rect: rect(0, 1080, 1920, 1080),
                work: rect(0, 1080, 1920, 1032),
                scale: 1.0,
            },
        ];
        let l = base_layout();
        // Pílula inteira no monitor de cima, perto da base: gruda na base dele.
        let s = settle((500, 1080 - 36 - 10 - 15), &l, &ms, false);
        assert_eq!(s.edge, Edge::Bottom);
        assert_eq!(s.position.monitor_rect, ms[0].rect);
        // Logo abaixo da junção: gruda no topo do de baixo.
        let s = settle((500, 1080 + 5 - 10), &l, &ms, false);
        assert_eq!(s.edge, Edge::Top);
        assert_eq!(s.position.monitor_rect, ms[1].rect);
    }

    #[test]
    fn switching_edges_changes_the_window_but_not_the_pill() {
        let ms = monitors();
        let top = base_layout();
        let bottom = layout_for(&test_theme(), 1.0, Edge::Bottom);
        // Da base para o topo: a janela perde a reserva e a pílula fica onde
        // foi solta (encostada no topo).
        let from_bottom = (500, 300 - bottom.pill.y as i32);
        let s = settle(from_bottom, &bottom, &ms, true);
        assert_eq!(s.edge, Edge::Top);
        assert_eq!(s.origin.1 as f64 + top.pill.y, 0.0);
        // O `fy` salvo é o do centro da pílula, com ou sem a reserva.
        let a = settle((500, 400), &top, &ms, false);
        let b = settle(
            (500, 400 - bottom.reserve_above as i32),
            &bottom,
            &ms,
            false,
        );
        assert_eq!(a.position.fy, b.position.fy);
        assert_eq!(a.edge, Edge::Free);
        assert_eq!(b.edge, Edge::Free);
    }

    #[test]
    fn saved_edge_wins_when_reopening() {
        let ms = monitors();
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom);
        // Barra de tarefas mudou: a pílula volta encostada na base nova.
        let o = place_at_edge((500, 300), &bl, &ms, Edge::Bottom);
        assert_eq!(o.1 as f64 + bl.pill.y + bl.pill.height, 1032.0);
        assert_eq!(o.0, 500);
        assert_eq!(place_at_edge((500, 300), &bl, &ms, Edge::Free), (500, 300));
    }

    #[test]
    fn missing_monitor_moves_the_bottom_edge_to_the_top() {
        let ms = monitors();
        let gone = saved("\\\\.\\DISPLAY9", rect(5000, 0, 800, 600), 0.5, 0.9);
        assert_eq!(edge_after_reopen(Some(&gone), &ms, Edge::Bottom), Edge::Top);
        let here = saved("\\\\.\\DISPLAY1", rect(0, 0, 1920, 1080), 0.5, 0.9);
        assert_eq!(
            edge_after_reopen(Some(&here), &ms, Edge::Bottom),
            Edge::Bottom
        );
        assert_eq!(edge_after_reopen(None, &ms, Edge::Bottom), Edge::Bottom);
        assert_eq!(edge_after_reopen(Some(&gone), &ms, Edge::Free), Edge::Free);
    }

    #[test]
    fn bottom_layout_reserves_room_for_the_card_above() {
        let top = base_layout();
        let bottom = layout_for(&test_theme(), 1.0, Edge::Bottom);
        assert_eq!(bottom.reserve_above, CARD_RESERVE);
        assert_eq!(bottom.pill.y, top.pill.y + CARD_RESERVE);
        assert_eq!(
            bottom.window_size.height,
            top.window_size.height + CARD_RESERVE
        );
        assert_eq!(
            layout_for(&test_theme(), 1.5, Edge::Bottom).reserve_above,
            480.0
        );
        assert_eq!(layout_for(&test_theme(), 1.0, Edge::Top), top);
    }

    #[test]
    fn bottom_region_is_the_strip_at_the_bottom_or_the_pill_without_the_reserve() {
        let l = layout_for(&test_theme(), 1.0, Edge::Bottom);
        for s in [1.0, 1.25, 1.5, 2.0] {
            let strip = strip_region(&l, s, Edge::Bottom, 1.0);
            let pill_bottom = ((l.pill.y + l.pill.height) * s).round() as i32;
            assert_eq!(strip.y + strip.height, pill_bottom, "escala {s}");
            assert_eq!(strip.height, STRIP_REGION_PX);
        }
        // À mostra (ou no modo sempre visível), a reserva não segura cliques.
        let shown = region_for(&l, 1.0, false, true, false, Edge::Bottom, 1.0).unwrap();
        assert_eq!(shown.y, (l.pill.y - l.margin) as i32);
        assert_eq!(shown.y + shown.height, l.window_size.height as i32);
        assert_eq!(
            region_for(&l, 1.0, true, true, false, Edge::Bottom, 1.0),
            Some(shown)
        );
        // Card aberto: a janela inteira.
        assert_eq!(
            region_for(&l, 1.0, true, true, true, Edge::Bottom, 1.0),
            None
        );
    }

    #[test]
    fn card_opens_above_inside_the_reserve_without_moving_the_window() {
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom);
        let work = MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1032,
        };
        // Pílula encostada na base.
        let origin = (800, (1032.0 - bl.pill.y - bl.pill.height) as i32);
        for h in [120.0, 260.0, CARD_RESERVE - CARD_GAP] {
            let p = card_placement(origin, &bl, 1.0, 280.0, h, &work);
            assert_eq!(p.card.side, CardSide::Above, "altura {h}");
            assert_eq!(p.origin, origin, "altura {h}: a janela não se move");
            assert_eq!(p.window_size, bl.window_size);
            assert_eq!(p.pill_y, bl.pill.y);
        }
        // Card maior que a reserva: a janela cresce para cima, como antes.
        let p = card_placement(origin, &bl, 1.0, 280.0, CARD_RESERVE + 50.0, &work);
        assert_eq!(p.card.side, CardSide::Above);
        assert!(p.origin.1 < origin.1);
    }

    #[test]
    fn strip_region_is_eight_physical_pixels_at_any_scale() {
        for s in [1.0, 1.25, 1.5, 2.0] {
            let l = base_layout();
            let r = strip_region(&l, s, Edge::Top, 1.0);
            assert_eq!(r.height, STRIP_REGION_PX, "escala {s}");
            assert_eq!(r.y, (l.margin * s).round() as i32);
            assert_eq!(r.x, (l.pill.x * s).round() as i32);
            assert_eq!(
                r.width,
                ((l.pill.x + l.pill.width) * s).round() as i32 - r.x
            );
            // SC-003 (spec 004b): com a pílula no topo, a região acaba antes
            // de 9 px físicos da borda.
            assert!(r.height < 9, "escala {s}");
        }
    }

    #[test]
    fn strip_width_follows_the_shared_table_and_stays_centered() {
        let text = std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../tests/fixtures/strip-width-cases.json"),
        )
        .unwrap();
        let table: serde_json::Value = serde_json::from_str(&text).unwrap();
        for case in table["cases"].as_array().unwrap() {
            let mut l = base_layout();
            l.pill.x = case["pillX"].as_f64().unwrap();
            l.pill.width = case["pillWidth"].as_f64().unwrap();
            let s = case["scale"].as_f64().unwrap();
            let len = case["stripLength"].as_f64().unwrap();
            for edge in [Edge::Top, Edge::Bottom] {
                let r = strip_region(&l, s, edge, len);
                assert_eq!(r.x as i64, case["x"].as_i64().unwrap(), "{case}");
                assert_eq!(r.width as i64, case["width"].as_i64().unwrap(), "{case}");
                // SC-003: só os 8 px físicos junto da borda.
                assert_eq!(r.height, STRIP_REGION_PX, "{case}");
                let edge_y = match edge {
                    Edge::Bottom => {
                        ((l.pill.y + l.pill.height) * s).round() as i32 - STRIP_REGION_PX
                    }
                    _ => (l.pill.y * s).round() as i32,
                };
                assert_eq!(r.y, edge_y, "{case}");
                // Centralizado: as sobras dos dois lados diferem no máximo 1 px.
                let left = r.x - (l.pill.x * s).round() as i32;
                let right = ((l.pill.x + l.pill.width) * s).round() as i32 - (r.x + r.width);
                assert!((left - right).abs() <= 1, "{case}");
            }
        }
    }

    #[test]
    fn region_is_the_strip_only_when_hidden() {
        let l = base_layout();
        assert_eq!(
            region_for(&l, 1.0, true, false, false, Edge::Top, 1.0),
            Some(strip_region(&l, 1.0, Edge::Top, 1.0))
        );
        assert_eq!(region_for(&l, 1.0, true, true, false, Edge::Top, 1.0), None);
        assert_eq!(region_for(&l, 1.0, true, false, true, Edge::Top, 1.0), None);
        assert_eq!(
            region_for(&l, 1.0, false, false, false, Edge::Top, 1.0),
            None
        );
        // DPI mudado com o mesmo layout: x e largura em px físicos.
        let at2 = region_for(&l, 2.0, true, false, false, Edge::Top, 1.0).unwrap();
        assert_eq!((at2.x, at2.width, at2.height), (20, 400, STRIP_REGION_PX));
        // Escala mudada: a região acompanha o novo tamanho.
        let big = layout(&test_theme(), 1.5);
        assert_eq!(
            region_for(&big, 1.25, true, false, false, Edge::Top, 1.0)
                .unwrap()
                .width,
            375
        );
    }

    #[test]
    fn pill_partly_outside_is_pulled_in() {
        let ms = monitors();
        let l = base_layout();
        // Arrastada para além da borda esquerda e de baixo da tela principal.
        let ((x, y), _) = settle_after_move((-150, 1050), &l, &ms).unwrap();
        // A pílula (margem 10) fica encostada na borda: canto = -10.
        assert_eq!(x, -10);
        assert_eq!(y + 10 + 36, 1032);
    }

    #[test]
    fn dropped_outside_every_monitor_goes_to_the_nearest() {
        let ms = monitors();
        let ((x, _), pos) = settle_after_move((5000, 200), &base_layout(), &ms).unwrap();
        assert_eq!(pos.monitor_name.as_deref(), Some("\\\\.\\DISPLAY2"));
        // Pílula de 300 px físicos encostada na borda direita (1920 + 2560).
        assert_eq!(x + 15 + 300, 4480);
    }

    #[test]
    fn mixed_scales_use_the_scale_of_the_right_monitor() {
        let ms = monitors();
        let l = base_layout();
        assert_eq!(physical_window_size(&l, ms[0].scale), (220.0, 56.0));
        assert_eq!(physical_window_size(&l, ms[1].scale), (330.0, 84.0));
        let (_, pos) = settle_after_move((3000, 600), &l, &ms).unwrap();
        assert_eq!(pos.monitor_rect, ms[1].rect);
    }

    #[test]
    fn save_then_load_returns_the_same_place() {
        let ms = monitors();
        let l = base_layout();
        for origin in [(400, 300), (2500, 900), (100, 20)] {
            let (settled, pos) = settle_after_move(origin, &l, &ms).unwrap();
            assert_eq!(decide_origin(Some(&pos), &ms, 0, &l), Some(settled));
        }
    }

    #[test]
    fn scale_change_keeps_the_pill_inside_the_work_area() {
        // T025a: a escala do monitor vai de 1,0 para 1,25 com o notch no canto.
        let mut ms = monitors();
        let l = base_layout();
        let (_, pos) = settle_after_move((1690, 970), &l, &ms).unwrap();
        ms[0].scale = 1.25;
        let (w, h) = physical_window_size(&l, 1.25);
        assert_eq!((w, h), (275.0, 70.0));
        let (x, y) = decide_origin(Some(&pos), &ms, 0, &l).unwrap();
        let margin = l.margin * 1.25;
        // Meio pixel de arredondamento é aceito.
        assert!(x as f64 + margin + 250.0 <= 1920.5, "{x}");
        assert!(y as f64 + margin + 45.0 <= 1032.5, "{y}");
    }

    #[test]
    fn scale_limits_steps_and_rounding() {
        assert_eq!(clamp_scale(3.0), 2.0);
        assert_eq!(clamp_scale(0.1), 0.5);
        assert_eq!(clamp_scale(1.234), 1.23);
        assert_eq!(clamp_scale(f64::NAN), 1.0);
        let mut s = 1.0;
        let mut seen = vec![];
        for _ in 0..3 {
            s = step_scale(s, 1);
            seen.push(s);
        }
        assert_eq!(seen, vec![1.1, 1.2, 1.3]);
        assert_eq!(step_scale(2.0, 1), 2.0);
        assert_eq!(step_scale(0.5, -1), 0.5);
        assert_eq!(step_scale(1.23, -1), 1.1);
    }

    #[test]
    fn resizing_keeps_the_center() {
        let (small, big) = (layout(&test_theme(), 1.0), layout(&test_theme(), 1.5));
        assert_eq!(
            keep_pill_center((100, 100), &small, &big, 1.0),
            (50.0, 91.0)
        );
        // Na base, com a reserva, o centro da pílula também fica no lugar.
        let (a, b) = (
            layout_for(&test_theme(), 1.0, Edge::Bottom),
            layout_for(&test_theme(), 1.5, Edge::Bottom),
        );
        let o = keep_pill_center((100, 100), &a, &b, 1.25);
        let before = (
            100.0 + pill_center(&a, 1.25).0,
            100.0 + pill_center(&a, 1.25).1,
        );
        let after = (o.0 + pill_center(&b, 1.25).0, o.1 + pill_center(&b, 1.25).1);
        assert_eq!(before, after);
    }

    #[test]
    fn growing_near_the_edge_is_pulled_back_inside() {
        let ms = monitors();
        let big = layout(&test_theme(), 2.0);
        // Pílula de 400 px junto à borda direita da tela principal.
        let origin = keep_pill_center((1690, 500), &layout(&test_theme(), 1.0), &big, 1.0);
        let (x, _) = clamp_origin(origin, &big, &ms[0]);
        assert_eq!(x + 10 + 400, 1920);
    }

    fn work_1080() -> MonitorRect {
        MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        }
    }

    fn pill_layout() -> Layout {
        layout(&test_theme(), 1.0)
    }

    #[test]
    fn card_opens_below_and_centered_with_room() {
        let l = pill_layout();
        let p = card_placement((800, 0), &l, 1.0, 280.0, 160.0, &work_1080());
        assert_eq!(p.card.side, CardSide::Below);
        // A janela não sai do lugar: só cresce para baixo (sem quadro fantasma).
        assert_eq!(p.origin, (800, 0));
        assert_eq!(p.window_size.width, l.window_size.width);
        assert_eq!((p.pill_x, p.pill_y), (l.pill.x, l.pill.y));
        // O card cabe na largura da janela e fica centralizado sob a pílula.
        assert_eq!(p.card.width, l.window_size.width);
        let card_center = p.card.x + p.card.width / 2.0;
        let pill_center = l.pill.x + l.pill.width / 2.0;
        assert!((card_center - pill_center).abs() < 1.0);
        assert!(p.card.y >= p.pill_y + l.pill.height);
        assert!(p.window_size.height >= p.card.y + 160.0);
    }

    #[test]
    fn narrower_card_keeps_its_width_and_stays_centered() {
        let l = pill_layout();
        let p = card_placement((800, 0), &l, 1.0, 150.0, 160.0, &work_1080());
        assert_eq!(p.card.width, 150.0);
        let card_center = p.card.x + 75.0;
        assert!((card_center - (l.pill.x + l.pill.width / 2.0)).abs() < 1.0);
        assert_eq!(p.origin, (800, 0));
    }

    #[test]
    fn card_opens_above_near_the_bottom() {
        let l = pill_layout();
        let p = card_placement((800, 980), &l, 1.0, 280.0, 160.0, &work_1080());
        assert_eq!(p.card.side, CardSide::Above);
        assert_eq!(p.origin.0, 800);
        assert!(p.origin.1 as f64 + p.card.y >= 0.0);
        assert!(p.card.y + p.card.height <= p.pill_y);
        // A pílula continua no mesmo lugar da tela.
        assert_eq!(p.origin.1 as f64 + p.pill_y, 980.0 + l.pill.y);
    }

    #[test]
    fn card_stays_on_screen_when_the_margin_is_outside() {
        let l = pill_layout();
        // Pílula encostada à esquerda: a margem transparente fica fora da tela.
        let left = card_placement((-6, 0), &l, 1.0, 280.0, 160.0, &work_1080());
        assert_eq!(left.origin, (-6, 0));
        assert!(left.origin.0 as f64 + left.card.x >= 0.0);
        let w = l.window_size.width;
        let right = card_placement(
            (1920 - w as i32 + 6, 0),
            &l,
            1.0,
            280.0,
            160.0,
            &work_1080(),
        );
        assert!(right.origin.0 as f64 + right.card.x + right.card.width <= 1920.0 + 0.5);
        assert!(right.card.width >= l.pill.width);
    }

    #[test]
    fn card_respects_monitor_scale_and_offset_monitors() {
        let l = pill_layout();
        let work = MonitorRect {
            x: 1920,
            y: 0,
            width: 2560,
            height: 1400,
        };
        let p = card_placement((2900, 10), &l, 1.5, 280.0, 160.0, &work);
        assert_eq!(p.card.side, CardSide::Below);
        assert_eq!(p.origin, (2900, 10));
        assert_eq!(p.card.width, l.window_size.width);
        let screen_x = p.origin.0 as f64 + p.card.x * 1.5;
        assert!(screen_x >= 1920.0);
    }

    #[test]
    fn tall_card_that_fits_nowhere_opens_below() {
        let l = pill_layout();
        let small = MonitorRect {
            x: 0,
            y: 0,
            width: 800,
            height: 200,
        };
        let p = card_placement((300, 80), &l, 1.0, 280.0, 400.0, &small);
        assert_eq!(p.card.side, CardSide::Below);
    }
}
