//! Medidas do notch (spec 002). O Rust é a única fonte do tamanho da janela e
//! do retângulo da pílula, para o CSS e a janela nunca divergirem (research.md R1).

use serde::Serialize;

use crate::preferences::{Edge, MAX_SCALE, MIN_SCALE, MonitorRect, Position};
use crate::theme::{Shape, Theme};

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
    /// Forma efetiva desenhada (spec 006, research.md R1).
    pub shape: Shape,
    /// Raio dos ombros da Gota, já escalado; 0 nas outras formas.
    pub shoulder: f64,
    pub window_size: WindowSize,
    pub pill: Pill,
    pub margin: f64,
    /// Espaço acima da pílula para o card abrir sem mover a janela, com o
    /// notch na borda de baixo (spec 004, research.md R2); 0 nas outras.
    pub reserve_above: f64,
    /// Espaço do lado de dentro da tela para o card abrir ao lado, com o
    /// notch numa lateral (spec 014, research.md R2); 0 nas outras bordas.
    pub reserve_side: f64,
    /// Partes lado a lado no Furo, no Dividido e no Líquido (spec 010,
    /// research.md R1); 1 nas outras formas.
    pub parts: u8,
    /// Espaço entre as partes, já escalado e arredondado; 0 nas outras.
    pub gap: f64,
}

/// Partes que as formas com partes mostram no máximo: todas as IAs do app,
/// sem "+N" (pedido do Rodrigo em 01/01/2027; antes, 3 e "+N").
pub const MAX_PARTS: u8 = MAX_ROWS;

/// Formas com uma parte por IA (spec 010).
pub fn has_parts(shape: Shape) -> bool {
    matches!(shape, Shape::Punch | Shape::Split | Shape::Liquid)
}

/// Largura e altura de cada parte, espaço entre elas e quantas, já na
/// escala (spec 010, research.md R1). A mesma conta de `partsGeometry` no
/// frontend (tests/fixtures/shape-parts-cases.json).
pub fn parts_geometry(theme: &Theme, scale: f64, shape: Shape, rows: u8) -> (f64, f64, f64, u8) {
    let n = rows.clamp(1, MAX_PARTS);
    let s = &theme.shapes;
    let (size, gap, height) = match shape {
        Shape::Punch => (s.punch.size, s.punch.gap, s.punch.size),
        Shape::Liquid => (s.liquid.size, s.liquid.gap, theme.size.height),
        _ => (s.split.size, s.split.gap, theme.size.height),
    };
    (
        (size * scale).round(),
        (height * scale).round(),
        (gap * scale).round(),
        n,
    )
}

/// Retângulo de cada parte, relativo ao canto da forma.
pub fn part_rects(layout: &Layout) -> Vec<Pill> {
    let p = &layout.pill;
    let n = f64::from(layout.parts.max(1));
    let width = (p.width - (n - 1.0) * layout.gap) / n;
    (0..layout.parts.max(1))
        .map(|i| Pill {
            x: f64::from(i) * (width + layout.gap),
            y: 0.0,
            width,
            height: p.height,
            radius: p.radius,
        })
        .collect()
}

/// Espaço reservado acima da pílula na borda de baixo, em px lógicos na
/// escala 1: o card mais alto do tema padrão (4 janelas) mais a folga.
pub const CARD_RESERVE: f64 = 320.0;

/// Largura mínima do card de detalhes, em px lógicos na escala 1: a janela
/// fechada nunca é mais estreita que isso mais as margens (spec 006, R8).
pub const CARD_MIN_WIDTH: f64 = 200.0;
/// Tamanho do card de detalhes em relação ao notch (pedido do Rodrigo,
/// 01/01/2027): 20% menor, sem mudar o notch. Igual a `CARD_SIZE` no
/// frontend (`themeToCss.ts`).
pub const CARD_SIZE: f64 = 0.8;

/// Largura do card de detalhes, em px lógicos, para a largura do tema e a
/// escala do notch: já com o `CARD_SIZE` e arredondada.
pub fn card_width(theme_width: f64, scale: f64) -> f64 {
    (theme_width * scale * CARD_SIZE).round()
}
/// IAs que o notch mostra no máximo (spec 006, FR-004).
pub const MAX_ROWS: u8 = crate::preferences::NOTCH_PROVIDERS.len() as u8;

/// Forma escolhida e quantas IAs o notch mostra (spec 006, data-model.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    pub chosen: Shape,
    pub rows: u8,
}

impl Default for Form {
    fn default() -> Self {
        Form {
            chosen: Shape::Pill,
            rows: 1,
        }
    }
}

/// Forma desenhada: a Gota só existe encostada numa borda; solta, vira
/// Pílula (spec 006, research.md R1).
///
/// Nas laterais (spec 014, FR-003), só a Pílula e o Cartão: as outras formas
/// viram Pílula até ganharem a versão vertical.
pub fn effective_shape(chosen: Shape, edge: Edge) -> Shape {
    match (chosen, edge) {
        (Shape::Drop, Edge::Free) => Shape::Pill,
        // Spec 016: nas laterais, todas as formas valem (giradas).
        (shape, _) => shape,
    }
}

/// Bordas laterais, onde o notch fica na vertical (spec 014).
pub fn is_side(edge: Edge) -> bool {
    matches!(edge, Edge::Left | Edge::Right)
}

/// Como `layout`, com a forma efetiva da borda e a reserva para o card
/// quando o notch está na base.
pub fn layout_for(theme: &Theme, scale: f64, edge: Edge, form: Form) -> Layout {
    let mut l = shape_layout(theme, scale, effective_shape(form.chosen, edge), form.rows);
    if edge == Edge::Bottom {
        let reserve = (CARD_RESERVE * scale).ceil();
        l.reserve_above = reserve;
        l.pill.y += reserve;
        l.window_size.height += reserve;
    }
    if is_side(edge) {
        side_layout(&mut l, theme, scale, edge);
    }
    l
}

/// Maior escala, até a escolhida, em que a forma cabe inteira na área útil do
/// monitor (spec 021): com 5 IAs, a Pílula em pé passava da altura de uma tela
/// baixa. `work`: largura e altura úteis em px lógicos; sem monitor conhecido,
/// vale a escala escolhida. A preferência do usuário não muda.
pub fn fit_scale(
    theme: &Theme,
    scale: f64,
    edge: Edge,
    form: Form,
    work: Option<(f64, f64)>,
) -> f64 {
    let Some((w, h)) = work.filter(|(w, h)| *w > 0.0 && *h > 0.0) else {
        return scale;
    };
    let mut fitted = scale;
    // A forma cresce em proporção à escala, a menos do arredondamento de cada
    // parte: poucas voltas bastam; o passo mínimo garante que a conta termina.
    for _ in 0..50 {
        let pill = layout_for(theme, fitted, edge, form).pill;
        let ratio = (w / pill.width).min(h / pill.height);
        if ratio >= 1.0 {
            break;
        }
        fitted = (fitted * ratio).min(fitted - 0.005).max(0.1);
    }
    fitted
}

/// O que decide o layout numa borda qualquer: tema, escala escolhida, forma e
/// a área útil do monitor (spec 021).
#[derive(Debug, Clone)]
pub struct LayoutSpec {
    pub theme: Theme,
    pub scale: f64,
    pub form: Form,
    pub work: Option<(f64, f64)>,
}

impl LayoutSpec {
    /// Layout na borda, já reduzido para caber na tela.
    pub fn at(&self, edge: Edge) -> Layout {
        let scale = fit_scale(&self.theme, self.scale, edge, self.form, self.work);
        layout_for(&self.theme, scale, edge, self.form)
    }
}

/// Área útil de um monitor em px lógicos.
pub fn logical_work(m: &MonitorInfo) -> (f64, f64) {
    (
        f64::from(m.work.width) / m.scale,
        f64::from(m.work.height) / m.scale,
    )
}

/// Monitor onde está o centro da forma, com a janela em `origin`.
pub fn monitor_of_window(
    origin: (i32, i32),
    layout: &Layout,
    monitors: &[MonitorInfo],
) -> Option<usize> {
    let first = monitor_for_point(origin.0 as f64, origin.1 as f64, monitors)?;
    let (cx, cy) = pill_center(layout, monitors[first].scale);
    monitor_for_point(origin.0 as f64 + cx, origin.1 as f64 + cy, monitors)
}

/// Layout nas laterais (spec 014, research.md R2): a Pílula fica em pé
/// (largura e altura trocadas), e a janela reserva, do lado de dentro da
/// tela, a largura do card e o espaço até ele; a altura cabe o card mais alto,
/// com a forma no meio.
fn side_layout(l: &mut Layout, theme: &Theme, scale: f64, edge: Edge) {
    let m = l.margin;
    // A forma fica em pé (spec 014; spec 016 para Gota, Furo, Dividido e
    // Líquido): largura e altura trocadas. O Cartão não gira.
    if l.shape != Shape::Card {
        std::mem::swap(&mut l.pill.width, &mut l.pill.height);
    }
    let reserve = card_width(theme.usage.card.width, scale) + (CARD_GAP * scale).ceil();
    // Folga acima e abaixo da forma: o card mais alto cabe mesmo preso ao pé
    // ou ao topo da área útil, sem a janela mover o canto (revisão de QA).
    let pad = ((CARD_RESERVE * scale).ceil() - l.pill.height).max(0.0);
    l.reserve_side = reserve;
    l.window_size = WindowSize {
        width: l.pill.width + 2.0 * m + reserve,
        height: l.pill.height + 2.0 * pad + 2.0 * m,
    };
    l.pill.x = if edge == Edge::Right { m + reserve } else { m };
    l.pill.y = m + pad;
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
#[cfg(test)]
pub fn layout(theme: &Theme, scale: f64) -> Layout {
    shape_layout(theme, scale, Shape::Pill, 1)
}

/// Tamanho da forma, centralizada na janela, com a margem de cada lado
/// (spec 006, research.md R3, R4, R5 e R8). `pill` é o retângulo da forma;
/// na Gota, inclui os ombros.
pub fn shape_layout(theme: &Theme, scale: f64, shape: Shape, rows: u8) -> Layout {
    let margin = margin(theme);
    let rows = rows.clamp(1, MAX_ROWS);
    let mut shoulder = 0.0;
    let mut parts = 1;
    let mut gap = 0.0;
    let (width, height, radius) = match shape {
        Shape::Punch | Shape::Split | Shape::Liquid => {
            let (part, height, g, n) = parts_geometry(theme, scale, shape, rows);
            parts = n;
            gap = g;
            (
                f64::from(n) * part + f64::from(n - 1) * g,
                height,
                height / 2.0,
            )
        }
        Shape::Pill => {
            let height = (theme.size.height * scale).round();
            (
                (theme.size.width_for(rows) * scale).round(),
                height,
                (theme.corner_radius * scale).min(height / 2.0),
            )
        }
        Shape::Card => {
            let c = &theme.shapes.card;
            let height = ((2.0 * c.padding + f64::from(rows) * c.row_height) * scale).round();
            (
                (c.width * scale).round(),
                height,
                (c.corner_radius * scale).min(height / 2.0),
            )
        }
        Shape::Drop => {
            let d = &theme.shapes.drop;
            let body = d.body_for(rows);
            shoulder = d.shoulder_radius * scale;
            (
                ((body + 2.0 * d.shoulder_radius) * scale).round(),
                (d.height * scale).round(),
                0.0,
            )
        }
    };
    let inner = width.max((CARD_MIN_WIDTH * scale).round());
    Layout {
        shape,
        shoulder,
        window_size: WindowSize {
            width: inner + 2.0 * margin,
            height: height + 2.0 * margin,
        },
        pill: Pill {
            x: margin + ((inner - width) / 2.0).floor(),
            y: margin,
            width,
            height,
            radius,
        },
        margin,
        reserve_above: 0.0,
        reserve_side: 0.0,
        parts,
        gap,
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

/// Borda escolhida ao soltar (FR-008 a FR-010; spec 014, research.md R1): a
/// até `snap` px lógicos (na escala do monitor) de uma borda da área útil,
/// encosta na mais próxima; no modo escondido, sempre a mais próxima. No
/// empate, fica a borda atual (`prefer`), para o notch não trocar de borda
/// sozinho no canto; sem ela, vale a ordem topo, base, esquerda, direita.
/// Uma lateral encostada em outro monitor (`shared`: esquerda, direita) não
/// conta: o traço ficaria no caminho do mouse entre os monitores.
pub fn choose_edge(
    pill: (f64, f64, f64, f64),
    work: &MonitorRect,
    snap_px: f64,
    hover: bool,
    prefer: Edge,
    shared: (bool, bool),
) -> Edge {
    let (left, top, w, h) = pill;
    let (wx, wy) = (work.x as f64, work.y as f64);
    let (wr, wb) = (wx + work.width as f64, wy + work.height as f64);
    let candidates: Vec<(Edge, f64)> = [
        (Edge::Top, top - wy),
        (Edge::Bottom, wb - (top + h)),
        (Edge::Left, left - wx),
        (Edge::Right, wr - (left + w)),
    ]
    .into_iter()
    .filter(|(e, _)| !(*e == Edge::Left && shared.0 || *e == Edge::Right && shared.1))
    .collect();
    let (mut edge, distance) = candidates
        .iter()
        .copied()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((Edge::Top, 0.0));
    if let Some(&(_, d)) = candidates.iter().find(|(e, _)| *e == prefer)
        && d <= distance + 0.5
    {
        edge = prefer;
    }
    if hover || distance <= snap_px {
        edge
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
    let (pw, ph) = (layout.pill.width * s, layout.pill.height * s);
    let top = match edge {
        Edge::Top => m.work.y as f64,
        Edge::Bottom => m.work.y as f64 + m.work.height as f64 - ph,
        Edge::Free | Edge::Left | Edge::Right => pill_top,
    };
    let left = match edge {
        Edge::Left => m.work.x as f64,
        Edge::Right => m.work.x as f64 + m.work.width as f64 - pw,
        _ => pill_left,
    };
    (
        (left - layout.pill.x * s).round() as i32,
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
    let mut pill_left = clamped.0 as f64 + current.pill.x * s;
    let mut pill_top = clamped.1 as f64 + current.pill.y * s;
    let (cw, ch) = (current.pill.width * s, current.pill.height * s);
    let edge = choose_edge(
        (pill_left, pill_top, cw, ch),
        &m.work,
        snap_distance * s,
        hover,
        layout_edge(current),
        shared_sides(m, monitors),
    );
    let next = layout_of(edge);
    // Troca de orientação (spec 014, research.md R5): o centro da forma fica
    // no lugar ao longo da borda, dentro da área útil.
    let (nw, nh) = (next.pill.width * s, next.pill.height * s);
    if (nw - cw).abs() > 0.5 || (nh - ch).abs() > 0.5 {
        if is_side(edge) {
            let w = &m.work;
            pill_top = clamp_axis(
                pill_top + ch / 2.0 - nh / 2.0,
                nh,
                w.y as f64,
                w.height as f64,
            );
        } else if current.pill.height > current.pill.width && next.pill.width > next.pill.height {
            let w = &m.work;
            pill_left = clamp_axis(
                pill_left + cw / 2.0 - nw / 2.0,
                nw,
                w.x as f64,
                w.width as f64,
            );
            pill_top = clamp_axis(
                pill_top + ch / 2.0 - nh / 2.0,
                nh,
                w.y as f64,
                w.height as f64,
            );
        } else {
            // Mesma orientação e outro tamanho (outro monitor, spec 021): a
            // forma que cresceu não passa da tela.
            let w = &m.work;
            pill_left = clamp_axis(pill_left, nw, w.x as f64, w.width as f64);
            pill_top = clamp_axis(pill_top, nh, w.y as f64, w.height as f64);
        }
    }
    let origin = origin_at_edge(pill_left, pill_top, &next, m, edge);
    Some(Settled {
        origin,
        position: position_for(origin, &next, m),
        edge,
    })
}

/// Borda de um layout, para o empate de `choose_edge`: a lateral ou a base
/// pela reserva; o resto conta como topo.
fn layout_edge(l: &Layout) -> Edge {
    if l.reserve_side > 0.0 {
        if l.pill.x > l.margin + 0.5 {
            Edge::Right
        } else {
            Edge::Left
        }
    } else if l.reserve_above > 0.0 {
        Edge::Bottom
    } else {
        Edge::Top
    }
}

/// Laterais do monitor encostadas em outro monitor (esquerda, direita).
fn shared_sides(m: &MonitorInfo, monitors: &[MonitorInfo]) -> (bool, bool) {
    let r = &m.rect;
    let overlaps = |o: &MonitorRect| o.y < r.y + r.height as i32 && r.y < o.y + o.height as i32;
    let left = monitors
        .iter()
        .any(|o| o.rect != *r && o.rect.x + o.rect.width as i32 == r.x && overlaps(&o.rect));
    let right = monitors
        .iter()
        .any(|o| o.rect != *r && o.rect.x == r.x + r.width as i32 && overlaps(&o.rect));
    (left, right)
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
    let pill_top = origin.1 as f64 + layout.pill.y * s;
    origin_at_edge(pill_left, pill_top, layout, m, edge)
}

/// Borda ao reabrir: se o monitor salvo sumiu, o notch vai para o topo do
/// principal, como na spec 002 (caso de borda da spec 004).
pub fn edge_after_reopen(saved: Option<&Position>, monitors: &[MonitorInfo], edge: Edge) -> Edge {
    let missing = saved.is_some_and(|p| find_saved_monitor(p, monitors).is_none());
    if missing && matches!(edge, Edge::Bottom | Edge::Left | Edge::Right) {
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
    if is_side(edge) {
        // Na lateral, o traço fica em pé junto da borda (spec 014, R6).
        let p = &layout.pill;
        let center = (p.y + p.height / 2.0) * s;
        let half = p.height * length / 2.0 * s;
        let y = (center - half).round() as i32;
        let bottom = (center + half).round() as i32;
        let x = match edge {
            Edge::Right => ((p.x + p.width) * s).round() as i32 - STRIP_REGION_PX,
            _ => (p.x * s).round() as i32,
        };
        return RegionRect {
            x,
            y,
            width: STRIP_REGION_PX,
            height: bottom - y,
        };
    }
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

/// Região da janela (spec 004, research.md R1; spec 006, research.md R2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Region {
    Rect(RegionRect),
    /// Retângulo de cantos arredondados. `diameter` é o da elipse do canto,
    /// como `CreateRoundRectRgn` recebe.
    RoundRect {
        rect: RegionRect,
        diameter: i32,
    },
    /// Contorno amostrado da Gota, em px físicos (spec 006, research.md R2).
    Polygon(Vec<(i32, i32)>),
    /// Várias regiões juntas (spec 010, research.md R2).
    Union(Vec<Region>),
}

/// Corpo e raio dos cantos de baixo da Gota (spec 006, research.md R3), a
/// partir do retângulo inteiro (largura na borda, com os ombros), da altura
/// e do raio dos ombros. A mesma conta de `dropGeometry` no frontend
/// (tests/fixtures/shape-drop-cases.json).
pub fn drop_geometry(width: f64, height: f64, shoulder: f64) -> (f64, f64) {
    let body = width - 2.0 * shoulder;
    (body, (body / 2.0).min(height - shoulder).max(0.0))
}

/// Pontos de um arco, de `from` a `to` graus (y para baixo), sem o primeiro.
fn arc(out: &mut Vec<(f64, f64)>, center: (f64, f64), radius: f64, from: f64, to: f64) {
    const STEPS: usize = 8;
    for i in 1..=STEPS {
        let a = (from + (to - from) * i as f64 / STEPS as f64).to_radians();
        out.push((center.0 + radius * a.cos(), center.1 + radius * a.sin()));
    }
}

/// Contorno da Gota encostada no topo, ampliado por `m`, em px lógicos
/// relativos ao canto do retângulo da forma: raio `+ m` nas curvas
/// convexas, `f − m` nos ombros côncavos (some se `f ≤ m`), e o lado da
/// tela passando da borda.
pub fn drop_outline(width: f64, height: f64, f: f64, m: f64) -> Vec<(f64, f64)> {
    let (_, r) = drop_geometry(width, height, f);
    let (w, h) = (width, height);
    let mut p = vec![(-m, -m), (w + m, -m), (w + m, 0.0)];
    if f > m {
        // Volta pela ponta do ombro até o arco côncavo.
        arc(&mut p, (w, 0.0), m, 0.0, 90.0);
        arc(&mut p, (w, f), f - m, 270.0, 180.0);
    } else {
        p.push((w - f + m, 0.0));
    }
    p.push((w - f + m, h - r));
    arc(&mut p, (w - f - r, h - r), r + m, 0.0, 90.0);
    p.push((f + r, h + m));
    arc(&mut p, (f + r, h - r), r + m, 90.0, 180.0);
    if f > m {
        p.push((f - m, f));
        arc(&mut p, (0.0, f), f - m, 0.0, -90.0);
        arc(&mut p, (0.0, 0.0), m, 90.0, 180.0);
    } else {
        p.push((f - m, 0.0));
        // Igual ao lado direito: a faixa do lado da tela fica inteira.
        p.push((-m, 0.0));
    }
    p
}

/// Contorno da forma ampliado pela margem, para a sombra continuar
/// aparecendo; fora dele, os cliques vão para o que está atrás (FR-007). A
/// reserva acima da forma, na base, também fica de fora.
pub fn shape_region(layout: &Layout, monitor_scale: f64, edge: Edge) -> Region {
    if is_side(edge) && layout.shape != Shape::Card {
        // Em pé (spec 016): a região da forma deitada, com x e y trocados.
        // A esquerda faz o papel do topo; a direita, o da base.
        let p = &layout.pill;
        let mut lying = *layout;
        lying.pill = Pill {
            x: p.y,
            y: p.x,
            width: p.height,
            height: p.width,
            radius: p.radius,
        };
        let as_edge = if edge == Edge::Right {
            Edge::Bottom
        } else {
            Edge::Top
        };
        return transpose(shape_region(&lying, monitor_scale, as_edge));
    }
    let s = monitor_scale;
    let m = layout.margin;
    let p = &layout.pill;
    if has_parts(layout.shape) {
        return parts_region(layout, s);
    }
    if layout.shape == Shape::Drop {
        let flip = edge == Edge::Bottom;
        let points = drop_outline(p.width, p.height, layout.shoulder, m)
            .into_iter()
            .map(|(x, y)| {
                let y = if flip { p.height - y } else { y };
                (
                    ((p.x + x) * s).round() as i32,
                    ((p.y + y) * s).round() as i32,
                )
            })
            .collect();
        return Region::Polygon(points);
    }
    let x = ((p.x - m) * s).round() as i32;
    let y = ((p.y - m) * s).round() as i32;
    let right = ((p.x + p.width + m) * s).round() as i32;
    let bottom = ((p.y + p.height + m) * s).round() as i32;
    let rect = RegionRect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    };
    Region::RoundRect {
        rect,
        diameter: (2.0 * (p.radius + m) * s).round() as i32,
    }
}

/// Troca x e y de uma região (forma em pé na lateral, spec 016).
fn transpose(region: Region) -> Region {
    let flip = |r: RegionRect| RegionRect {
        x: r.y,
        y: r.x,
        width: r.height,
        height: r.width,
    };
    match region {
        Region::Rect(r) => Region::Rect(flip(r)),
        Region::RoundRect { rect, diameter } => Region::RoundRect {
            rect: flip(rect),
            diameter,
        },
        Region::Polygon(points) => {
            Region::Polygon(points.into_iter().map(|(x, y)| (y, x)).collect())
        }
        Region::Union(parts) => Region::Union(parts.into_iter().map(transpose).collect()),
    }
}

/// Região das formas com partes (spec 010, research.md R2): cada parte
/// ampliada pela margem, menos nos lados que dão para outra parte, que param
/// na borda da parte: o espaço entre as partes fica todo fora, e o clique ali
/// passa (FR-006). No Líquido, uma ponte liga as bolhas vizinhas, como o
/// filtro desenha.
pub fn parts_region(layout: &Layout, monitor_scale: f64) -> Region {
    let s = monitor_scale;
    let m = layout.margin;
    let p = &layout.pill;
    let rects = part_rects(layout);
    let last = rects.len() - 1;
    let mut out = Vec::new();
    for (i, r) in rects.iter().enumerate() {
        let left = if i == 0 { m } else { 0.0 };
        let x = ((p.x + r.x - left) * s).round() as i32;
        let y = ((p.y - m) * s).round() as i32;
        let x2 = if i == last {
            ((p.x + r.x + r.width + m) * s).round() as i32
        } else {
            // O `CreateRoundRectRgn` inclui a coluna da direita: tira 1 para
            // ela não cair no espaço.
            ((p.x + r.x + r.width) * s).round() as i32 - 1
        };
        let y2 = ((p.y + r.height + m) * s).round() as i32;
        out.push(Region::RoundRect {
            rect: RegionRect {
                x,
                y,
                width: x2 - x,
                height: y2 - y,
            },
            diameter: (2.0 * (r.radius + m) * s).round() as i32,
        });
        if layout.shape == Shape::Liquid && i < last {
            // Ponte até a bolha da direita: metade da altura, no meio.
            let bx = ((p.x + r.x + r.width / 2.0) * s).round() as i32;
            let bx2 = ((p.x + rects[i + 1].x + r.width / 2.0) * s).round() as i32;
            let by = ((p.y + r.height / 4.0) * s).round() as i32;
            let by2 = ((p.y + r.height * 3.0 / 4.0) * s).round() as i32;
            out.push(Region::Rect(RegionRect {
                x: bx,
                y: by,
                width: bx2 - bx,
                height: by2 - by,
            }));
        }
    }
    Region::Union(out)
}

/// Região da janela: só o traço com o notch escondido; a janela inteira
/// (`None`) com o card de detalhes aberto; a forma no resto.
pub fn region_for(
    layout: &Layout,
    monitor_scale: f64,
    hover_mode: bool,
    revealed: bool,
    card_open: bool,
    edge: Edge,
    strip_length: f64,
) -> Option<Region> {
    if card_open {
        None
    } else if hover_mode && !revealed {
        Some(Region::Rect(strip_region(
            layout,
            monitor_scale,
            edge,
            strip_length,
        )))
    } else {
        Some(shape_region(layout, monitor_scale, edge))
    }
}

/// Escala do notch dentro dos limites (50% a 175% do padrão na tela),
/// arredondada a 0,01 (FR-010).
pub fn clamp_scale(scale: f64) -> f64 {
    if !scale.is_finite() {
        return crate::preferences::DEFAULT_SCALE;
    }
    (scale.clamp(MIN_SCALE, MAX_SCALE) * 100.0).round() / 100.0
}

/// Faixa do tamanho como a tela mostra, em % do padrão.
pub const MIN_PERCENT: u32 = 50;
pub const MAX_PERCENT: u32 = 175;

/// Tamanho como a tela mostra: o padrão (escala 1,15) é 100% (pedido do
/// Rodrigo, 01/01/2027).
pub fn scale_percent(scale: f64) -> u32 {
    (clamp_scale(scale) / crate::preferences::DEFAULT_SCALE * 100.0).round() as u32
}

/// Escala interna para um tamanho em % do padrão.
pub fn scale_from_percent(percent: f64) -> f64 {
    clamp_scale(percent * crate::preferences::DEFAULT_SCALE / 100.0)
}

/// Um passo de 10 pontos do tamanho mostrado (100% → 110% → 120%), contado
/// em pontos inteiros para não acumular erro de arredondamento.
pub fn step_scale(scale: f64, steps: i32) -> f64 {
    let percent =
        (scale_percent(scale) as i32 + 10 * steps).clamp(MIN_PERCENT as i32, MAX_PERCENT as i32);
    scale_from_percent(f64::from(percent))
}

/// Espaço entre a pílula e o card de detalhes (px lógicos).
pub const CARD_GAP: f64 = 6.0;

/// Lado do card em relação à pílula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CardSide {
    Below,
    Above,
    /// Nas laterais, à esquerda ou à direita da forma (spec 014).
    Left,
    Right,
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

/// Onde o card abre, pela borda (spec 014, FR-005).
pub fn card_placement_for(
    edge: Edge,
    closed_origin: (i32, i32),
    layout: &Layout,
    monitor_scale: f64,
    card_width: f64,
    card_height: f64,
    work: &MonitorRect,
) -> CardPlacement {
    if is_side(edge) {
        side_card_placement(
            edge,
            closed_origin,
            layout,
            monitor_scale,
            card_width,
            card_height,
            work,
        )
    } else {
        card_placement(
            closed_origin,
            layout,
            monitor_scale,
            card_width,
            card_height,
            work,
        )
    }
}

/// Card ao lado da forma, para dentro da tela, centralizado na altura dela e
/// preso à área útil (spec 014, research.md R4). A reserva do layout faz a
/// janela quase nunca mexer o canto; se o card passar dela, a janela cresce.
pub fn side_card_placement(
    edge: Edge,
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
    let (cw, ch, gap) = (card_width * s, card_height * s, CARD_GAP * s);
    let (card_x, side) = if edge == Edge::Right {
        (pill_left - gap - cw, CardSide::Left)
    } else {
        (pill_left + pw + gap, CardSide::Right)
    };
    let card_y = clamp_axis(
        pill_top + ph / 2.0 - ch / 2.0,
        ch,
        work.y as f64,
        work.height as f64,
    );
    let left = ox.min(card_x).floor();
    let top = oy.min(card_y).floor();
    let right = (ox + closed_w).max(card_x + cw);
    let bottom = (oy + closed_h).max(card_y + ch);
    CardPlacement {
        origin: (left as i32, top as i32),
        window_size: WindowSize {
            width: ((right - left) / s).ceil(),
            height: ((bottom - top) / s).ceil(),
        },
        pill_x: (ox - left) / s + layout.pill.x,
        pill_y: (oy - top) / s + layout.pill.y,
        card: CardRect {
            x: (card_x - left) / s,
            y: (card_y - top) / s,
            width: card_width,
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
            |e| layout_for(&test_theme(), 1.0, e, Form::default()),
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
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
        assert_eq!(down.origin.1 as f64 + bl.pill.y + bl.pill.height, 1032.0);
        assert_eq!(down.origin.0, 500);
        // No monitor a 150%, a margem conta em px físicos.
        assert_eq!(settle((2800, 300), &l, &ms, true).origin.1, -15);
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

    fn form(chosen: Shape, rows: u8) -> Form {
        Form { chosen, rows }
    }

    #[test]
    fn drop_left_free_is_drawn_as_a_pill() {
        assert_eq!(effective_shape(Shape::Drop, Edge::Free), Shape::Pill);
        assert_eq!(effective_shape(Shape::Drop, Edge::Top), Shape::Drop);
        assert_eq!(effective_shape(Shape::Drop, Edge::Bottom), Shape::Drop);
        assert_eq!(effective_shape(Shape::Card, Edge::Free), Shape::Card);
        let theme = default_theme();
        let free = layout_for(&theme, 1.0, Edge::Free, form(Shape::Drop, 2));
        assert_eq!(free, layout_for(&theme, 1.0, Edge::Free, Form::default()));
        assert_eq!(free.shape, Shape::Pill);
        let top = layout_for(&theme, 1.0, Edge::Top, form(Shape::Drop, 2));
        assert_eq!(top.shape, Shape::Drop);
    }

    #[test]
    fn shapes_scale_without_changing_their_proportions() {
        let theme = default_theme();
        let card = &theme.shapes.card;
        let drop = &theme.shapes.drop;
        for scale in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0] {
            let c = shape_layout(&theme, scale, Shape::Card, 2);
            assert_eq!(c.pill.width, (card.width * scale).round(), "{scale}");
            assert_eq!(
                c.pill.height,
                ((2.0 * card.padding + 2.0 * card.row_height) * scale).round()
            );
            assert_eq!(c.pill.radius, card.corner_radius * scale);
            let d1 = shape_layout(&theme, scale, Shape::Drop, 1);
            let d2 = shape_layout(&theme, scale, Shape::Drop, 2);
            // Na Gota, o retângulo inclui os ombros (research.md R3).
            assert_eq!(
                d1.pill.width,
                ((drop.width + 2.0 * drop.shoulder_radius) * scale).round()
            );
            assert_eq!(
                d2.pill.width,
                ((drop.width_two + 2.0 * drop.shoulder_radius) * scale).round()
            );
            assert_eq!(d1.pill.height, (drop.height * scale).round());
            for l in [&c, &d1, &d2] {
                // A forma fica no meio da janela, com a margem em volta.
                let left = l.pill.x;
                let right = l.window_size.width - l.pill.x - l.pill.width;
                assert!((left - right).abs() <= 1.0, "{scale}");
                assert_eq!(l.pill.y, l.margin);
                assert_eq!(l.window_size.height, l.pill.height + 2.0 * l.margin);
            }
        }
    }

    #[test]
    fn card_grows_with_the_rows_and_drop_with_two_ais() {
        let theme = default_theme();
        let card = |rows| shape_layout(&theme, 1.0, Shape::Card, rows).pill.height;
        assert_eq!(card(1), 50.0);
        assert_eq!(card(4), 152.0);
        // Com o Gemini (spec 019), até 5 linhas; fora de 1 a 5, ajustado.
        assert_eq!(card(5), 186.0);
        assert_eq!(card(0), card(1));
        assert_eq!(card(9), card(5));
        let drop = |rows| shape_layout(&theme, 1.0, Shape::Drop, rows).pill.width;
        assert_eq!(drop(1), 116.0);
        assert_eq!(drop(2), 172.0);
        // Spec 010: com 3, cabem os 3 anéis. Desde a v0.17.0, com 4 cabem os
        // 4 (a quarta IA cresce o que a terceira cresceu), sem "+N".
        assert_eq!(drop(3), 267.0);
        assert_eq!(drop(4), 362.0);
    }

    #[test]
    fn closed_window_is_never_narrower_than_the_smallest_card() {
        let theme = default_theme();
        for scale in [0.5, 1.0, 1.5, 2.0] {
            let l = shape_layout(&theme, scale, Shape::Drop, 1);
            let min = (CARD_MIN_WIDTH * scale).round() + 2.0 * l.margin;
            assert!(l.window_size.width >= min, "{scale}");
            // O card abre com pelo menos 200 px, encostado na forma, sem cobri-la.
            let p = card_placement((800, 0), &l, 1.0, 320.0 * scale, 160.0, &work_1080());
            assert!(p.card.width >= (CARD_MIN_WIDTH * scale).round(), "{scale}");
            assert!(p.card.y >= p.pill_y + l.pill.height);
            assert!(p.card.y - (p.pill_y + l.pill.height) <= CARD_GAP * 1.0 + 1.0);
            let card = shape_layout(&theme, scale, Shape::Card, 4);
            let p = card_placement((800, 0), &card, 1.0, 320.0 * scale, 160.0, &work_1080());
            assert!(p.card.width >= (CARD_MIN_WIDTH * scale).round());
            assert!(p.card.y >= p.pill_y + card.pill.height);
        }
    }

    #[test]
    fn new_shapes_respect_a_taskbar_at_the_top_and_the_bottom_reserve() {
        let mut ms = monitors();
        ms[0].work = rect(0, 48, 1920, 1032);
        let theme = default_theme();
        for f in [form(Shape::Card, 4), form(Shape::Drop, 2)] {
            let current = layout_for(&theme, 1.0, Edge::Top, f);
            let s = settle_with_edge(
                (500, 400),
                &current,
                |e| layout_for(&theme, 1.0, e, f),
                &ms,
                24.0,
                true,
            )
            .unwrap();
            assert_eq!(s.origin.1 + current.margin as i32, 48, "{f:?}");
            let bottom = layout_for(&theme, 1.0, Edge::Bottom, f);
            assert_eq!(bottom.reserve_above, CARD_RESERVE);
            assert_eq!(bottom.shape, f.chosen);
        }
    }

    /// O caminho de `notch_window::refit`: centro mantido e depois
    /// reencostado na borda (spec 006, FR-003a).
    fn refit_on(
        origin: (i32, i32),
        old: &Layout,
        f: Form,
        edge: Edge,
        hover: bool,
    ) -> (Settled, Layout) {
        refit_at(origin, old, f, edge, hover, 1.0)
    }

    fn refit_at(
        origin: (i32, i32),
        old: &Layout,
        f: Form,
        edge: Edge,
        hover: bool,
        monitor_scale: f64,
    ) -> (Settled, Layout) {
        let theme = default_theme();
        let ms = monitors();
        let new = layout_for(&theme, 1.0, edge, f);
        let target = keep_pill_center(origin, old, &new, monitor_scale);
        let s = settle_with_edge(
            (target.0.round() as i32, target.1.round() as i32),
            &new,
            |e| layout_for(&theme, 1.0, e, f),
            &ms,
            24.0,
            hover,
        )
        .unwrap();
        let after = layout_for(&theme, 1.0, s.edge, f);
        (s, after)
    }

    #[test]
    fn changing_shape_or_rows_keeps_the_notch_on_its_edge_and_on_screen() {
        let theme = default_theme();
        let ms = monitors();
        let work = ms[0].work;
        let forms = [
            Form::default(),
            form(Shape::Card, 1),
            form(Shape::Card, 4),
            form(Shape::Drop, 1),
            form(Shape::Drop, 2),
        ];
        for edge in [Edge::Top, Edge::Bottom] {
            for from in forms {
                for to in forms {
                    // Começa encostado na borda.
                    let old_free = layout_for(&theme, 1.0, edge, from);
                    let start = settle_with_edge(
                        (800, if edge == Edge::Top { 0 } else { 900 }),
                        &old_free,
                        |e| layout_for(&theme, 1.0, e, from),
                        &ms,
                        24.0,
                        true,
                    )
                    .unwrap();
                    assert_eq!(start.edge, edge);
                    let (s, after) = refit_on(start.origin, &old_free, to, edge, true);
                    assert_eq!(s.edge, edge, "{from:?} → {to:?} em {edge:?}");
                    let top = s.origin.1 as f64 + after.pill.y;
                    let bottom = top + after.pill.height;
                    match edge {
                        Edge::Top => assert_eq!(top, work.y as f64),
                        _ => assert_eq!(bottom, (work.y + work.height as i32) as f64),
                    }
                }
            }
        }
        // No monitor de 150%: Pílula → Cartão de 4 linhas continua na base.
        let old = layout_for(&theme, 1.0, Edge::Bottom, Form::default());
        let start = settle_with_edge(
            (2500, 1300),
            &old,
            |e| layout_for(&theme, 1.0, e, Form::default()),
            &ms,
            24.0,
            true,
        )
        .unwrap();
        assert_eq!(start.edge, Edge::Bottom);
        let (s2, after) = refit_at(
            start.origin,
            &old,
            form(Shape::Card, 4),
            Edge::Bottom,
            true,
            1.5,
        );
        assert_eq!(s2.edge, Edge::Bottom);
        let bottom = s2.origin.1 as f64 + (after.pill.y + after.pill.height) * 1.5;
        assert!((bottom - 1392.0).abs() <= 1.0, "{bottom}");
        // Solto, longe das bordas, continua solto e dentro da tela.
        let old = layout_for(&theme, 1.0, Edge::Free, Form::default());
        let (s, after) = refit_on((800, 400), &old, form(Shape::Card, 4), Edge::Free, false);
        assert_eq!(s.edge, Edge::Free);
        assert!(s.origin.1 as f64 + after.pill.y + after.pill.height <= 1032.0);
    }

    #[test]
    fn visible_region_follows_the_shape_widened_by_the_margin() {
        let theme = default_theme();
        for f in [Form::default(), form(Shape::Card, 1), form(Shape::Card, 4)] {
            for edge in [Edge::Top, Edge::Bottom, Edge::Free] {
                let l = layout_for(&theme, 1.0, edge, f);
                // Visível e sem card, nunca a janela inteira (também no topo).
                assert!(region_for(&l, 1.0, false, true, false, edge, 0.5).is_some());
                for s in [1.0, 1.25, 1.5, 2.0] {
                    let Region::RoundRect { rect, diameter } = shape_region(&l, s, Edge::Top)
                    else {
                        panic!("forma arredondada")
                    };
                    let m = l.margin;
                    assert_eq!(rect.x, ((l.pill.x - m) * s).round() as i32, "{f:?} {s}");
                    assert_eq!(
                        rect.x + rect.width,
                        ((l.pill.x + l.pill.width + m) * s).round() as i32
                    );
                    assert_eq!(rect.y, ((l.pill.y - m) * s).round() as i32);
                    assert_eq!(diameter, (2.0 * (l.pill.radius + m) * s).round() as i32);
                    // A janela fechada é mais larga que a forma estreita: a
                    // sobra fica de fora da região (R8).
                    assert!(rect.x >= 0);
                    assert!(rect.x + rect.width <= (l.window_size.width * s).ceil() as i32);
                }
            }
        }
    }

    #[test]
    fn narrow_pill_sits_in_the_middle_of_the_wider_window() {
        let mut theme = default_theme();
        theme.size.width = 80.0;
        theme.size.height = 24.0;
        theme.corner_radius = 12.0;
        let l = shape_layout(&theme, 1.0, Shape::Pill, 1);
        assert_eq!(l.window_size.width, CARD_MIN_WIDTH + 2.0 * l.margin);
        assert_eq!(l.pill.x, l.margin + 60.0);
        // A região não pega as sobras dos lados.
        let Region::RoundRect { rect, .. } = shape_region(&l, 1.0, Edge::Top) else {
            panic!()
        };
        assert_eq!(rect.x, 60);
        assert_eq!(rect.width, 80 + 2 * l.margin as i32);
        // O traço fica centrado na pílula, não na janela.
        let strip = strip_region(&l, 1.0, Edge::Top, 0.5);
        assert_eq!(strip.x, (l.pill.x + 20.0) as i32);
    }

    #[test]
    fn parts_follow_the_shared_table_with_the_frontend() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/shape-parts-cases.json");
        let table: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        for case in table["cases"].as_array().unwrap() {
            let shape = Shape::from_id(case["shape"].as_str().unwrap()).unwrap();
            let scale = case["scale"].as_f64().unwrap();
            let rows = case["rows"].as_u64().unwrap() as u8;
            let l = shape_layout(&default_theme(), scale, shape, rows);
            let e = &case["expected"];
            let name = case["name"].as_str().unwrap();
            assert_eq!(u64::from(l.parts), e["parts"].as_u64().unwrap(), "{name}");
            assert_eq!(l.gap, e["gap"].as_f64().unwrap(), "{name}");
            assert_eq!(l.pill.width, e["width"].as_f64().unwrap(), "{name}");
            assert_eq!(l.pill.height, e["height"].as_f64().unwrap(), "{name}");
            assert_eq!(l.pill.radius, l.pill.height / 2.0, "{name}");
            let rects = part_rects(&l);
            let xs: Vec<f64> = rects.iter().map(|r| r.x).collect();
            let expected: Vec<f64> = e["xs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect();
            assert_eq!(xs, expected, "{name}");
            for r in &rects {
                assert_eq!(r.width, e["partWidth"].as_f64().unwrap(), "{name}");
            }
        }
    }

    #[test]
    fn split_region_lets_clicks_through_the_gap() {
        let l = shape_layout(&default_theme(), 1.0, Shape::Split, 2);
        let Region::Union(parts) = shape_region(&l, 1.0, Edge::Top) else {
            panic!("partes separadas")
        };
        assert_eq!(parts.len(), 2);
        let rect = |r: &Region| match r {
            Region::RoundRect { rect, .. } => *rect,
            _ => panic!(),
        };
        let (a, b) = (rect(&parts[0]), rect(&parts[1]));
        // Lado de fora com a margem inteira; o espaço visível inteiro fica
        // fora (a região do GDI inclui a coluna `x + width`).
        assert_eq!(a.x, (l.pill.x - l.margin) as i32);
        let gap_start = (l.pill.x + 104.0) as i32;
        let gap_end = gap_start + l.gap as i32;
        assert_eq!(a.x + a.width, gap_start - 1);
        assert_eq!(b.x, gap_end);
        assert_eq!(b.x + b.width, (l.pill.x + l.pill.width + l.margin) as i32);
        // Em 150%, o mesmo.
        let Region::Union(parts) = shape_region(&l, 1.5, Edge::Top) else {
            panic!()
        };
        let (a, b) = (rect(&parts[0]), rect(&parts[1]));
        assert!(a.x + a.width < ((l.pill.x + 104.0) * 1.5).round() as i32);
        assert!(b.x >= ((l.pill.x + 104.0 + l.gap) * 1.5).round() as i32);
    }

    #[test]
    fn punch_parts_are_circles_and_liquid_has_bridges() {
        let punch = shape_layout(&default_theme(), 1.0, Shape::Punch, 3);
        assert_eq!(
            (punch.pill.width, punch.pill.height),
            (3.0 * 64.0 + 2.0 * 12.0, 64.0)
        );
        let Region::Union(parts) = shape_region(&punch, 1.0, Edge::Bottom) else {
            panic!()
        };
        assert_eq!(parts.len(), 3);
        for part in &parts {
            let Region::RoundRect { rect, diameter } = part else {
                panic!()
            };
            assert_eq!(*diameter, rect.height, "canto de um círculo");
        }
        let liquid = shape_layout(&default_theme(), 1.0, Shape::Liquid, 2);
        let Region::Union(parts) = shape_region(&liquid, 1.0, Edge::Top) else {
            panic!()
        };
        // Duas bolhas e uma ponte no meio.
        assert_eq!(parts.len(), 3);
        let Region::Rect(bridge) = &parts[1] else {
            panic!("ponte")
        };
        assert!(bridge.width > liquid.gap as i32);
        assert!(bridge.height < liquid.pill.height as i32);
    }

    #[test]
    fn pill_and_drop_grow_for_three_ais() {
        let theme = default_theme();
        let two = shape_layout(&theme, 1.0, Shape::Pill, 2);
        let three = shape_layout(&theme, 1.0, Shape::Pill, 3);
        assert_eq!(two.pill.width, 240.0);
        assert_eq!(three.pill.width, 320.0, "sem widthThree, width + 80");
        let drop = shape_layout(&theme, 1.0, Shape::Drop, 3);
        assert_eq!(drop.pill.width, 267.0);
        assert_eq!(shape_layout(&theme, 1.0, Shape::Drop, 4).pill.width, 362.0);
        // Com 4 IAs, a Pílula cresce mais 80 (v0.17.0).
        assert_eq!(shape_layout(&theme, 1.0, Shape::Pill, 4).pill.width, 400.0);
        // Com 5 IAs, a Pílula cresce mais 80 (spec 019, sem "+N").
        assert_eq!(shape_layout(&theme, 1.0, Shape::Pill, 5).pill.width, 480.0);
        assert_eq!(shape_layout(&theme, 1.0, Shape::Drop, 5).pill.width, 458.0);
        // Acima do número de IAs do app, nada cresce mais.
        for shape in [
            Shape::Pill,
            Shape::Drop,
            Shape::Split,
            Shape::Punch,
            Shape::Liquid,
        ] {
            assert_eq!(
                shape_layout(&theme, 1.0, shape, 9),
                shape_layout(&theme, 1.0, shape, 5),
                "{shape:?}"
            );
        }
        assert_eq!((two.parts, two.gap), (1, 0.0));
    }

    #[test]
    fn drop_measures_follow_the_shared_table_with_the_frontend() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/shape-drop-cases.json");
        let table: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        for case in table["cases"].as_array().unwrap() {
            let mut theme = default_theme();
            theme.font.size = case["fontSize"].as_f64().unwrap();
            theme.shapes.drop = serde_json::from_value(case["drop"].clone()).unwrap();
            let scale = case["scale"].as_f64().unwrap();
            let rows = case["rows"].as_u64().unwrap() as u8;
            let edge = if case["edge"] == "bottom" {
                Edge::Bottom
            } else {
                Edge::Top
            };
            let l = layout_for(
                &theme,
                scale,
                edge,
                Form {
                    chosen: Shape::Drop,
                    rows,
                },
            );
            let e = &case["expected"];
            let name = case["name"].as_str().unwrap();
            assert_eq!(l.shape, Shape::Drop, "{name}");
            assert_eq!(l.pill.width, e["edgeWidth"].as_f64().unwrap(), "{name}");
            assert_eq!(l.pill.height, e["height"].as_f64().unwrap(), "{name}");
            assert!(
                (l.shoulder - e["shoulder"].as_f64().unwrap()).abs() < 1e-6,
                "{name}"
            );
            let (body, r) = drop_geometry(l.pill.width, l.pill.height, l.shoulder);
            assert!(
                (body - e["bodyWidth"].as_f64().unwrap()).abs() < 1e-6,
                "{name}"
            );
            assert!((r - e["radius"].as_f64().unwrap()).abs() < 1e-6, "{name}");
        }
    }

    /// Ponto dentro do polígono (raio para a direita).
    fn inside_polygon(points: &[(i32, i32)], x: f64, y: f64) -> bool {
        let mut inside = false;
        let n = points.len();
        for i in 0..n {
            let (xi, yi) = (points[i].0 as f64, points[i].1 as f64);
            let (xj, yj) = (
                points[(i + n - 1) % n].0 as f64,
                points[(i + n - 1) % n].1 as f64,
            );
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                inside = !inside;
            }
        }
        inside
    }

    #[test]
    fn drop_region_follows_the_drop_and_lets_clicks_beside_the_tip_through() {
        for shoulder in [16.0, 10.0, 4.0] {
            // Ombro maior, igual e menor que a margem (10 px no tema padrão).
            let mut theme = default_theme();
            theme.shapes.drop.shoulder_radius = shoulder;
            for edge in [Edge::Top, Edge::Bottom] {
                for s in [1.0, 1.5, 2.0] {
                    let l = layout_for(
                        &theme,
                        1.0,
                        edge,
                        Form {
                            chosen: Shape::Drop,
                            rows: 1,
                        },
                    );
                    let Some(Region::Polygon(points)) =
                        region_for(&l, s, false, true, false, edge, 0.5)
                    else {
                        panic!("polígono")
                    };
                    let p = &l.pill;
                    let m = l.margin;
                    let flip = |y: f64| {
                        if edge == Edge::Bottom {
                            p.y + p.height - (y - p.y)
                        } else {
                            y
                        }
                    };
                    let at = |x: f64, y: f64| inside_polygon(&points, x * s, flip(y) * s);
                    let name = format!("ombro {shoulder}, {edge:?}, {s}");
                    // A forma inteira fica dentro: centro, ombros junto da
                    // borda e o meio da ponta.
                    assert!(at(p.x + p.width / 2.0, p.y + p.height / 2.0), "{name}");
                    assert!(at(p.x + 1.0, p.y + 0.5), "{name}");
                    assert!(at(p.x + p.width - 1.0, p.y + 0.5), "{name}");
                    assert!(at(p.x + p.width / 2.0, p.y + p.height + m - 2.0), "{name}");
                    // Ao lado da ponta, a mais da margem do contorno: fora.
                    let (_, r) = drop_geometry(p.width, p.height, l.shoulder);
                    let corner = (p.x + l.shoulder + r, p.y + p.height - r);
                    let d = (r + m + 2.0) / std::f64::consts::SQRT_2;
                    assert!(!at(corner.0 - d, corner.1 + d), "{name}");
                    // Ao lado do corpo, abaixo do ombro: fora.
                    if l.shoulder > m {
                        assert!(!at(p.x + 1.0, p.y + l.shoulder + 1.0), "{name}");
                    }
                    // A faixa do lado da tela fica inteira, dos dois lados.
                    assert!(at(p.x - m * 0.5, p.y - m * 0.25), "{name}");
                    assert!(at(p.x + p.width + m * 0.5, p.y - m * 0.25), "{name}");
                    // A sobra da janela, dos lados da forma, também fica fora.
                    assert!(!at(p.x - m - 2.0, p.y + p.height / 2.0), "{name}");
                }
            }
        }
    }

    #[test]
    fn transparent_corner_is_outside_the_region() {
        // Um ponto além da margem, na diagonal do canto do Cartão, cai fora
        // da elipse do canto da região.
        let theme = default_theme();
        let l = layout_for(&theme, 1.0, Edge::Top, form(Shape::Card, 2));
        let Region::RoundRect { rect, diameter } = shape_region(&l, 1.0, Edge::Top) else {
            panic!()
        };
        let r = diameter as f64 / 2.0;
        let (cx, cy) = (rect.x as f64 + r, rect.y as f64 + r);
        let inside = |x: f64, y: f64| {
            if x < cx && y < cy {
                (x - cx).powi(2) + (y - cy).powi(2) <= r * r
            } else {
                x >= rect.x as f64 && y >= rect.y as f64
            }
        };
        assert!(!inside(rect.x as f64 + 1.0, rect.y as f64 + 1.0));
        assert!(inside(l.pill.x + l.pill.width / 2.0, l.pill.y + 1.0));
        // Em outras escalas: um ponto na diagonal do canto da forma, a mais
        // de `margin` do contorno, fica fora; a forma fica dentro.
        for s in [1.25, 1.5, 2.0] {
            let Region::RoundRect { rect, diameter } = shape_region(&l, s, Edge::Top) else {
                panic!()
            };
            let r = diameter as f64 / 2.0;
            let (cx, cy) = (rect.x as f64 + r, rect.y as f64 + r);
            let corner_radius = l.pill.radius * s;
            let (fx, fy) = (l.pill.x * s + corner_radius, l.pill.y * s + corner_radius);
            let d = (corner_radius + l.margin * s + 2.0) / std::f64::consts::SQRT_2;
            assert!((fx - d - cx).powi(2) + (fy - d - cy).powi(2) > r * r, "{s}");
            let inner = (corner_radius - 1.0) / std::f64::consts::SQRT_2;
            assert!(
                (fx - inner - cx).powi(2) + (fy - inner - cy).powi(2) <= r * r,
                "{s}"
            );
        }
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
        let bottom = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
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
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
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
        let bottom = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
        assert_eq!(bottom.reserve_above, CARD_RESERVE);
        assert_eq!(bottom.pill.y, top.pill.y + CARD_RESERVE);
        assert_eq!(
            bottom.window_size.height,
            top.window_size.height + CARD_RESERVE
        );
        assert_eq!(
            layout_for(&test_theme(), 1.5, Edge::Bottom, Form::default()).reserve_above,
            480.0
        );
        assert_eq!(
            layout_for(&test_theme(), 1.0, Edge::Top, Form::default()),
            top
        );
    }

    #[test]
    fn bottom_region_is_the_strip_at_the_bottom_or_the_pill_without_the_reserve() {
        let l = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
        for s in [1.0, 1.25, 1.5, 2.0] {
            let strip = strip_region(&l, s, Edge::Bottom, 1.0);
            let pill_bottom = ((l.pill.y + l.pill.height) * s).round() as i32;
            assert_eq!(strip.y + strip.height, pill_bottom, "escala {s}");
            assert_eq!(strip.height, STRIP_REGION_PX);
        }
        // À mostra (ou no modo sempre visível), a reserva não segura cliques.
        let shown = region_for(&l, 1.0, false, true, false, Edge::Bottom, 1.0).unwrap();
        let Region::RoundRect { rect, .. } = shown else {
            panic!("forma arredondada")
        };
        assert_eq!(rect.y, (l.pill.y - l.margin) as i32);
        assert_eq!(rect.y + rect.height, l.window_size.height as i32);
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
        let bl = layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default());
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
            Some(Region::Rect(strip_region(&l, 1.0, Edge::Top, 1.0)))
        );
        // À mostra, a forma; com o card aberto, a janela inteira.
        assert_eq!(
            region_for(&l, 1.0, true, true, false, Edge::Top, 1.0),
            Some(shape_region(&l, 1.0, Edge::Top))
        );
        assert_eq!(region_for(&l, 1.0, true, false, true, Edge::Top, 1.0), None);
        assert_eq!(
            region_for(&l, 1.0, false, false, false, Edge::Top, 1.0),
            Some(shape_region(&l, 1.0, Edge::Top))
        );
        // DPI mudado com o mesmo layout: x e largura em px físicos.
        let Some(Region::Rect(at2)) = region_for(&l, 2.0, true, false, false, Edge::Top, 1.0)
        else {
            panic!("traço")
        };
        assert_eq!((at2.x, at2.width, at2.height), (20, 400, STRIP_REGION_PX));
        // Escala mudada: a região acompanha o novo tamanho.
        let big = layout(&test_theme(), 1.5);
        let Some(Region::Rect(strip)) = region_for(&big, 1.25, true, false, false, Edge::Top, 1.0)
        else {
            panic!("traço")
        };
        assert_eq!(strip.width, 375);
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
        assert_eq!(clamp_scale(3.0), MAX_SCALE);
        assert_eq!(clamp_scale(0.1), MIN_SCALE);
        assert_eq!(clamp_scale(1.234), 1.23);
        assert_eq!(clamp_scale(f64::NAN), crate::preferences::DEFAULT_SCALE);
        // O padrão (1,15) aparece como 100%; os passos andam 10 pontos
        // do tamanho mostrado.
        assert_eq!(scale_percent(1.15), 100);
        assert_eq!(scale_percent(MIN_SCALE), MIN_PERCENT);
        assert_eq!(scale_percent(MAX_SCALE), MAX_PERCENT);
        assert_eq!(scale_percent(step_scale(1.15, 1)), 110);
        assert_eq!(scale_percent(step_scale(1.15, -1)), 90);
        let mut s = 1.15;
        let mut seen = vec![];
        for _ in 0..3 {
            s = step_scale(s, 1);
            seen.push(scale_percent(s));
        }
        assert_eq!(seen, vec![110, 120, 130]);
        assert_eq!(step_scale(MAX_SCALE, 1), MAX_SCALE);
        assert_eq!(step_scale(MIN_SCALE, -1), MIN_SCALE);
        // Todo passo de 5 pontos da faixa volta ao mesmo número na tela.
        for p in (MIN_PERCENT..=MAX_PERCENT).step_by(5) {
            assert_eq!(scale_percent(scale_from_percent(f64::from(p))), p, "{p}");
        }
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
            layout_for(&test_theme(), 1.0, Edge::Bottom, Form::default()),
            layout_for(&test_theme(), 1.5, Edge::Bottom, Form::default()),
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

    // Spec 014: notch vertical nas laterais.

    fn side_reserve(theme: &Theme) -> f64 {
        card_width(theme.usage.card.width, 1.0) + CARD_GAP.ceil()
    }

    #[test]
    fn card_is_a_fifth_smaller_than_the_notch_without_changing_the_notch() {
        // Pedido do Rodrigo (01/01/2027): card 20% menor, notch igual.
        assert_eq!(card_width(280.0, 1.0), 224.0);
        assert_eq!(card_width(280.0, 1.15), (280.0f64 * 1.15 * 0.8).round());
        let theme = test_theme();
        let left = layout_for(&theme, 1.15, Edge::Left, Form::default());
        let top = layout_for(&theme, 1.15, Edge::Top, Form::default());
        assert_eq!(
            left.reserve_side,
            card_width(theme.usage.card.width, 1.15) + (CARD_GAP * 1.15).ceil()
        );
        assert_eq!(
            (left.pill.width, left.pill.height),
            (top.pill.height, top.pill.width)
        );
    }

    #[test]
    fn side_edges_stand_the_pill_up_and_reserve_room_for_the_card() {
        let theme = test_theme();
        let top = layout_for(&theme, 1.0, Edge::Top, Form::default());
        let left = layout_for(&theme, 1.0, Edge::Left, Form::default());
        let right = layout_for(&theme, 1.0, Edge::Right, Form::default());
        // Largura e altura trocadas, mesmo raio (FR-002).
        assert_eq!((left.pill.width, left.pill.height), (36.0, 200.0));
        assert_eq!(left.pill.radius, top.pill.radius);
        assert_eq!(left.shape, Shape::Pill);
        let reserve = side_reserve(&theme);
        assert_eq!(left.reserve_side, reserve);
        assert_eq!(left.reserve_above, 0.0);
        assert_eq!(left.window_size.width, 36.0 + 2.0 * left.margin + reserve);
        // Folga acima e abaixo para o card mais alto caber preso ao topo ou ao pé.
        let pad = CARD_RESERVE - 200.0;
        assert_eq!(
            left.window_size.height,
            200.0 + 2.0 * pad + 2.0 * left.margin
        );
        // A forma fica no meio da altura; a reserva, do lado de dentro.
        assert_eq!(left.pill.x, left.margin);
        assert_eq!(right.pill.x, right.margin + reserve);
        assert_eq!(left.pill.y, left.margin + pad);
        assert_eq!(left.pill.y, right.pill.y);
        // Com 3 IAs a Pílula fica mais alta, como na horizontal fica mais larga.
        let three = layout_for(&default_theme(), 1.0, Edge::Left, form(Shape::Pill, 3));
        let three_top = layout_for(&default_theme(), 1.0, Edge::Top, form(Shape::Pill, 3));
        assert_eq!(three.pill.height, three_top.pill.width);
    }

    #[test]
    fn side_edges_draw_every_shape_standing_up() {
        let theme = default_theme();
        for edge in [Edge::Left, Edge::Right] {
            // Spec 016: todas as formas valem na lateral, em pé.
            for shape in [
                Shape::Pill,
                Shape::Drop,
                Shape::Punch,
                Shape::Split,
                Shape::Liquid,
            ] {
                assert_eq!(effective_shape(shape, edge), shape, "{shape:?}");
                let side = layout_for(&theme, 1.0, edge, form(shape, 2));
                let top = layout_for(&theme, 1.0, Edge::Top, form(shape, 2));
                assert_eq!(side.shape, shape);
                assert_eq!(
                    (side.pill.width, side.pill.height),
                    (top.pill.height, top.pill.width),
                    "{shape:?}"
                );
                assert_eq!(side.parts, top.parts);
            }
            assert_eq!(effective_shape(Shape::Card, edge), Shape::Card);
            // O Cartão não gira (FR-003 da spec 014).
            let card = layout_for(&theme, 1.0, edge, form(Shape::Card, 2));
            let card_top = layout_for(&theme, 1.0, Edge::Top, form(Shape::Card, 2));
            assert_eq!(card.pill.width, card_top.pill.width);
            assert_eq!(card.pill.height, card_top.pill.height);
            assert!(card.reserve_side > 0.0);
        }
        assert!(is_side(Edge::Left) && is_side(Edge::Right));
        assert!(!is_side(Edge::Top) && !is_side(Edge::Bottom) && !is_side(Edge::Free));
    }

    #[test]
    fn side_regions_are_the_lying_region_transposed() {
        let theme = default_theme();
        let bounds = |r: &Region| -> (i32, i32, i32, i32) {
            let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            let mut add = |x: i32, y: i32| {
                b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            };
            fn walk(r: &Region, add: &mut dyn FnMut(i32, i32)) {
                match r {
                    Region::Rect(q) | Region::RoundRect { rect: q, .. } => {
                        add(q.x, q.y);
                        add(q.x + q.width, q.y + q.height);
                    }
                    Region::Polygon(p) => p.iter().for_each(|&(x, y)| add(x, y)),
                    Region::Union(u) => u.iter().for_each(|r| walk(r, add)),
                }
            }
            walk(r, &mut add);
            b
        };
        for shape in [Shape::Drop, Shape::Punch, Shape::Split, Shape::Liquid] {
            for edge in [Edge::Left, Edge::Right] {
                let l = layout_for(&theme, 1.0, edge, form(shape, 3));
                let r = shape_region(&l, 1.0, edge);
                let (x0, y0, x1, y1) = bounds(&r);
                let p = l.pill;
                // A região cobre a forma em pé (mais a margem) e fica nela.
                assert!(
                    x0 <= p.x as i32 && x1 >= (p.x + p.width) as i32,
                    "{shape:?} {edge:?}"
                );
                assert!(
                    y0 <= p.y as i32 && y1 >= (p.y + p.height) as i32,
                    "{shape:?} {edge:?}"
                );
                assert!(y1 - y0 > x1 - x0, "em pé: mais alta que larga ({shape:?})");
                assert!(
                    x1 <= l.window_size.width as i32 + 1 && y1 <= l.window_size.height as i32 + 1
                );
            }
            // Com partes, uma região por parte, empilhadas de cima para baixo.
            if has_parts(shape) {
                let l = layout_for(&theme, 1.0, Edge::Left, form(shape, 3));
                let Region::Union(parts) = shape_region(&l, 1.0, Edge::Left) else {
                    panic!("{shape:?}");
                };
                let ys: Vec<i32> = parts
                    .iter()
                    .filter_map(|r| match r {
                        Region::RoundRect { rect, .. } => Some(rect.y),
                        _ => None,
                    })
                    .collect();
                assert_eq!(ys.len(), 3);
                assert!(ys.windows(2).all(|w| w[0] < w[1]));
            }
        }
        // Gota: o lado reto fica na borda da tela (esquerda ou direita).
        let left = layout_for(&theme, 1.0, Edge::Left, form(Shape::Drop, 1));
        let Region::Polygon(pts) = shape_region(&left, 1.0, Edge::Left) else {
            panic!()
        };
        assert!(pts.iter().any(|&(x, _)| x < left.pill.x as i32));
        let right = layout_for(&theme, 1.0, Edge::Right, form(Shape::Drop, 1));
        let Region::Polygon(pts) = shape_region(&right, 1.0, Edge::Right) else {
            panic!()
        };
        assert!(
            pts.iter()
                .any(|&(x, _)| x > (right.pill.x + right.pill.width) as i32)
        );
    }

    #[test]
    fn choose_edge_looks_at_the_four_edges() {
        let work = rect(0, 0, 1920, 1032);
        // Perto da esquerda: encosta nela; longe de tudo: fica solta.
        assert_eq!(
            choose_edge(
                (10.0, 400.0, 200.0, 36.0),
                &work,
                24.0,
                false,
                Edge::Top,
                (false, false)
            ),
            Edge::Left
        );
        assert_eq!(
            choose_edge(
                (1700.0, 400.0, 200.0, 36.0),
                &work,
                24.0,
                false,
                Edge::Top,
                (false, false)
            ),
            Edge::Right
        );
        assert_eq!(
            choose_edge(
                (500.0, 400.0, 200.0, 36.0),
                &work,
                24.0,
                false,
                Edge::Top,
                (false, false)
            ),
            Edge::Free
        );
        // No canto, o topo ganha o empate (comportamento de antes).
        assert_eq!(
            choose_edge(
                (0.0, 0.0, 200.0, 36.0),
                &work,
                24.0,
                false,
                Edge::Top,
                (false, false)
            ),
            Edge::Top
        );
        // Modo escondido: sempre a mais próxima (FR-009).
        assert_eq!(
            choose_edge(
                (300.0, 500.0, 200.0, 36.0),
                &work,
                24.0,
                true,
                Edge::Top,
                (false, false)
            ),
            Edge::Left
        );
        assert_eq!(
            choose_edge(
                (1500.0, 500.0, 200.0, 36.0),
                &work,
                24.0,
                true,
                Edge::Top,
                (false, false)
            ),
            Edge::Right
        );
        assert_eq!(
            choose_edge(
                (900.0, 100.0, 200.0, 36.0),
                &work,
                24.0,
                true,
                Edge::Top,
                (false, false)
            ),
            Edge::Top
        );
    }

    #[test]
    fn snapping_to_a_side_stands_the_pill_up_at_the_same_height() {
        let ms = monitors();
        let l = base_layout();
        // Pílula a 10 px da esquerda, centro em y = 400 + 10 + 18.
        let s = settle((0, 400), &l, &ms, false);
        assert_eq!(s.edge, Edge::Left);
        let v = layout_for(&test_theme(), 1.0, Edge::Left, Form::default());
        assert_eq!(s.origin.0 as f64 + v.pill.x, 0.0);
        let center_y = s.origin.1 as f64 + v.pill.y + v.pill.height / 2.0;
        assert_eq!(center_y, 428.0);
        // Reabrir volta ao mesmo lugar (FR-004).
        assert_eq!(decide_origin(Some(&s.position), &ms, 0, &v), Some(s.origin));
        assert_eq!(place_at_edge(s.origin, &v, &ms, Edge::Left), s.origin);
        // Na direita, encosta na borda direita da área útil.
        let r = settle((1700, 400), &l, &ms[..1], false);
        assert_eq!(r.edge, Edge::Right);
        let rl = layout_for(&test_theme(), 1.0, Edge::Right, Form::default());
        assert_eq!(r.origin.0 as f64 + rl.pill.x + rl.pill.width, 1920.0);
        // Perto do canto, a Pílula em pé não passa da área útil.
        let low = settle((0, 960), &l, &ms, false);
        assert_eq!(low.edge, Edge::Left);
        assert!(low.origin.1 as f64 + v.pill.y + v.pill.height <= 1032.0);
    }

    #[test]
    fn leaving_a_side_lays_the_pill_down_at_the_same_place() {
        let ms = monitors();
        let v = layout_for(&test_theme(), 1.0, Edge::Left, Form::default());
        // Pílula em pé solta a 5 px do topo, com o centro em x = 318.
        let origin = (300 - v.pill.x as i32, 5 - v.pill.y as i32);
        let s = settle(origin, &v, &ms, false);
        assert_eq!(s.edge, Edge::Top);
        let h = layout_for(&test_theme(), 1.0, Edge::Top, Form::default());
        assert_eq!(s.origin.0 as f64 + h.pill.x + h.pill.width / 2.0, 318.0);
        assert_eq!(s.origin.1 as f64 + h.pill.y, 0.0);
        // Perto do canto, deitada, ela não passa da esquerda da área útil.
        let corner = settle((40 - v.pill.x as i32, 5 - v.pill.y as i32), &v, &ms, false);
        assert_eq!(corner.edge, Edge::Top);
        assert_eq!(corner.origin.0 as f64 + h.pill.x, 0.0);
        // Solta no meio da tela, vira horizontal com o mesmo centro.
        let mid = (800 - v.pill.x as i32, 400 - v.pill.y as i32);
        let free = settle(mid, &v, &ms, false);
        assert_eq!(free.edge, Edge::Free);
        let f = layout_for(&test_theme(), 1.0, Edge::Free, Form::default());
        assert_eq!(free.origin.0 as f64 + f.pill.x + f.pill.width / 2.0, 818.0);
        assert_eq!(free.origin.1 as f64 + f.pill.y + f.pill.height / 2.0, 500.0);
    }

    #[test]
    fn a_missing_monitor_moves_a_side_to_the_top() {
        let ms = monitors();
        let gone = saved("\\\\.\\DISPLAY9", rect(5000, 0, 800, 600), 0.0, 0.5);
        for edge in [Edge::Left, Edge::Right] {
            assert_eq!(edge_after_reopen(Some(&gone), &ms, edge), Edge::Top);
            let here = saved("\\\\.\\DISPLAY1", rect(0, 0, 1920, 1080), 0.0, 0.5);
            assert_eq!(edge_after_reopen(Some(&here), &ms, edge), edge);
        }
    }

    #[test]
    fn side_strip_stands_up_against_the_edge() {
        let theme = test_theme();
        let left = layout_for(&theme, 1.0, Edge::Left, Form::default());
        let r = strip_region(&left, 1.0, Edge::Left, 0.5);
        assert_eq!(r.x, left.pill.x as i32);
        assert_eq!(r.width, STRIP_REGION_PX);
        assert_eq!(r.height, 100);
        assert_eq!(r.y as f64, left.pill.y + 50.0);
        let right = layout_for(&theme, 1.0, Edge::Right, Form::default());
        let r = strip_region(&right, 2.0, Edge::Right, 0.5);
        assert_eq!(
            r.x,
            ((right.pill.x + right.pill.width) * 2.0) as i32 - STRIP_REGION_PX
        );
        assert_eq!(r.width, STRIP_REGION_PX);
        assert_eq!(r.height, 200);
        // Fora do traço, a região é a forma ampliada pela margem (FR-010).
        let Region::RoundRect { rect: shape, .. } = shape_region(&left, 1.0, Edge::Left) else {
            panic!("a Pílula em pé é um retângulo arredondado");
        };
        assert_eq!(shape.width as f64, left.pill.width + 2.0 * left.margin);
        assert_eq!(shape.height as f64, left.pill.height + 2.0 * left.margin);
    }

    #[test]
    fn side_card_opens_beside_the_pill_without_moving_the_window() {
        let theme = test_theme();
        let work = rect(0, 0, 1920, 1032);
        let card_w = card_width(theme.usage.card.width, 1.0);
        // Na esquerda: o card abre à direita da Pílula, dentro da reserva.
        let left = layout_for(&theme, 1.0, Edge::Left, Form::default());
        let origin = (-(left.pill.x as i32), 300);
        let p = card_placement_for(Edge::Left, origin, &left, 1.0, card_w, 200.0, &work);
        assert_eq!(p.card.side, CardSide::Right);
        assert_eq!(p.origin, origin);
        assert_eq!(p.card.x, left.pill.x + left.pill.width + CARD_GAP);
        assert_eq!(p.card.y + 100.0, left.pill.y + left.pill.height / 2.0);
        assert_eq!((p.pill_x, p.pill_y), (left.pill.x, left.pill.y));
        assert!(p.card.x + p.card.width <= p.window_size.width);
        // Na direita: à esquerda da Pílula, também sem mover.
        let right = layout_for(&theme, 1.0, Edge::Right, Form::default());
        let rx = 1920 - (right.pill.x + right.pill.width) as i32;
        let p = card_placement_for(Edge::Right, (rx, 300), &right, 1.0, card_w, 200.0, &work);
        assert_eq!(p.card.side, CardSide::Left);
        assert_eq!(p.origin, (rx, 300));
        assert_eq!(p.card.x + card_w + CARD_GAP, right.pill.x);
        assert!(p.card.x >= 0.0);
        // Perto do topo, o card desce para caber no monitor, ao lado.
        let high = (-(left.pill.x as i32), -(left.pill.y as i32));
        let p = card_placement_for(Edge::Left, high, &left, 1.0, card_w, 280.0, &work);
        assert_eq!(high.1 as f64 + p.card.y - (p.pill_y - left.pill.y), 0.0);
        assert_eq!(p.card.side, CardSide::Right);
        // Card mais alto que a reserva: a janela cresce e a Pílula fica parada.
        let p = card_placement_for(Edge::Left, origin, &left, 1.0, card_w, 600.0, &work);
        let pill_screen = p.origin.1 as f64 + p.pill_y;
        assert_eq!(pill_screen, origin.1 as f64 + left.pill.y);
        assert!(p.card.y >= 0.0 && p.card.y + 600.0 <= p.window_size.height);
        // No topo e na base, o card continua abrindo embaixo ou em cima.
        let top = layout_for(&theme, 1.0, Edge::Top, Form::default());
        let t = card_placement_for(Edge::Top, (500, -10), &top, 1.0, card_w, 200.0, &work);
        assert_eq!(
            t,
            card_placement((500, -10), &top, 1.0, card_w, 200.0, &work)
        );
    }

    #[test]
    fn a_second_settle_keeps_the_side_near_the_corners() {
        // Revisão de QA: a Pílula em pé presa no canto empatava com o topo ou a
        // base, e o `settle` seguinte (do Moved) trocava a borda.
        let one = &monitors()[..1];
        let l = base_layout();
        for hover in [false, true] {
            for (origin, edge) in [
                ((0, 30), Edge::Left),
                ((0, 960), Edge::Left),
                ((1700, 30), Edge::Right),
                ((1700, 960), Edge::Right),
            ] {
                let first = settle(origin, &l, one, hover);
                assert_eq!(first.edge, edge, "{origin:?}");
                let now = layout_for(&test_theme(), 1.0, first.edge, Form::default());
                let again = settle(first.origin, &now, one, hover);
                assert_eq!(
                    (again.edge, again.origin),
                    (first.edge, first.origin),
                    "{origin:?}"
                );
            }
        }
    }

    #[test]
    fn a_side_taskbar_moves_the_edge_of_the_work_area() {
        // Barra de tarefas de 48 px na esquerda.
        let ms = vec![MonitorInfo {
            name: Some("\\\\.\\DISPLAY1".into()),
            rect: rect(0, 0, 1920, 1080),
            work: rect(48, 0, 1872, 1080),
            scale: 1.5,
        }];
        let l = base_layout();
        let s = settle((60, 400), &l, &ms, false);
        assert_eq!(s.edge, Edge::Left);
        let v = layout_for(&test_theme(), 1.0, Edge::Left, Form::default());
        assert_eq!(s.origin.0 as f64 + v.pill.x * 1.5, 48.0);
        // A barra some: ao reabrir, a Pílula volta a encostar na borda.
        let mut wide = ms.clone();
        wide[0].work = rect(0, 0, 1920, 1080);
        let back = place_at_edge(s.origin, &v, &wide, Edge::Left);
        assert_eq!(back.0 as f64 + v.pill.x * 1.5, 0.0);
        assert_eq!(back.1, s.origin.1);
        // Na direita, a barra de 48 px fica fora da área útil.
        let mut right = ms.clone();
        right[0].work = rect(0, 0, 1872, 1080);
        let r = settle((1650, 400), &l, &right, false);
        assert_eq!(r.edge, Edge::Right);
        let rl = layout_for(&test_theme(), 1.0, Edge::Right, Form::default());
        // A origem é em pixels físicos inteiros: em 150%, a borda da Pílula
        // pode ficar a meio pixel da barra (card 20% menor, reserva ímpar).
        let edge = r.origin.0 as f64 + (rl.pill.x + rl.pill.width) * 1.5;
        assert!((edge - 1872.0).abs() <= 0.5, "{edge}");
    }

    #[test]
    fn a_side_shared_with_another_monitor_is_not_an_edge() {
        // Monitor 1 (1,0) à esquerda do 2 (1,5): a borda entre eles não conta.
        let ms = monitors();
        assert_eq!(shared_sides(&ms[0], &ms), (false, true));
        assert_eq!(shared_sides(&ms[1], &ms), (true, false));
        let l = base_layout();
        // Perto da borda compartilhada, no modo escondido, vai para o topo.
        assert_eq!(settle((1700, 400), &l, &ms, true).edge, Edge::Top);
        assert_eq!(settle((1930, 500), &l, &ms, true).edge, Edge::Top);
        // A borda direita do monitor 2 continua valendo.
        assert_eq!(settle((4300, 600), &l, &ms, true).edge, Edge::Right);
    }

    #[test]
    fn side_card_near_the_bottom_does_not_move_the_window() {
        let theme = default_theme();
        let work = rect(0, 0, 1920, 1032);
        let card_w = card_width(theme.usage.card.width, 1.0);
        let left = layout_for(&theme, 1.0, Edge::Left, Form::default());
        // Pílula com o pé no pé da área útil, e o card mais alto do tema.
        let oy = 1032 - (left.pill.y + left.pill.height) as i32;
        let origin = (-(left.pill.x as i32), oy);
        for h in [200.0, 300.0, CARD_RESERVE] {
            let p = card_placement_for(Edge::Left, origin, &left, 1.0, card_w, h, &work);
            assert_eq!(p.origin, origin, "card de {h}");
            assert!(origin.1 as f64 + p.card.y + h <= 1032.0, "card de {h}");
            assert!(p.card.y >= 0.0, "card de {h}");
        }
        // E no topo da área útil.
        let top = (-(left.pill.x as i32), -(left.pill.y as i32));
        let p = card_placement_for(Edge::Left, top, &left, 1.0, card_w, CARD_RESERVE, &work);
        assert_eq!(p.origin, top);
        assert_eq!(top.1 as f64 + p.card.y, 0.0);
    }

    #[test]
    fn right_side_region_is_the_pill_with_the_margin() {
        let right = layout_for(&test_theme(), 1.0, Edge::Right, Form::default());
        let Region::RoundRect { rect: r, .. } = shape_region(&right, 1.0, Edge::Right) else {
            panic!("a Pílula em pé é um retângulo arredondado");
        };
        assert_eq!(r.x as f64, right.pill.x - right.margin);
        assert_eq!(r.width as f64, right.pill.width + 2.0 * right.margin);
        // A reserva do card fica fora da região (FR-010).
        assert!(r.x as f64 >= right.reserve_side);
    }

    /// Spec 021, SC-001: as seis formas com 1 a 5 IAs cabem numa tela de
    /// 1366×768 com a barra de tarefas, nas quatro bordas e solta, em toda a
    /// faixa de tamanho e nas escalas de exibição comuns.
    #[test]
    fn every_shape_fits_a_low_screen_at_every_size() {
        let theme = test_theme();
        for display in [1.0, 1.25, 1.5] {
            let m = MonitorInfo {
                name: None,
                rect: rect(0, 0, 1366, 768),
                work: rect(0, 0, 1366, 728),
                scale: display,
            };
            let (w, h) = logical_work(&m);
            for shape in [
                Shape::Pill,
                Shape::Card,
                Shape::Drop,
                Shape::Punch,
                Shape::Split,
                Shape::Liquid,
            ] {
                for rows in 1..=MAX_ROWS {
                    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right, Edge::Free] {
                        for percent in [50.0, 100.0, 130.0, 175.0] {
                            let spec = LayoutSpec {
                                theme: theme.clone(),
                                scale: scale_from_percent(percent),
                                form: form(shape, rows),
                                work: Some((w, h)),
                            };
                            let p = spec.at(edge).pill;
                            assert!(
                                p.width <= w && p.height <= h,
                                "{shape:?} {rows} IAs {edge:?} {percent}% em {display}: {}x{}",
                                p.width,
                                p.height
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_size_that_fits_is_never_changed_and_a_reduced_one_uses_the_screen() {
        let theme = test_theme();
        let five = form(Shape::Pill, 5);
        let low = Some((1366.0, 728.0));
        // Cabe: fica exatamente a escolhida. Sem monitor: também.
        assert_eq!(fit_scale(&theme, 1.15, Edge::Left, five, low), 1.15);
        assert_eq!(
            fit_scale(&theme, MAX_SCALE, Edge::Left, five, None),
            MAX_SCALE
        );
        // Deitada no topo, a mesma Pílula cabe na largura.
        assert_eq!(
            fit_scale(&theme, MAX_SCALE, Edge::Top, five, low),
            MAX_SCALE
        );
        // Em pé não cabe (o defeito da issue 41): reduz só o necessário.
        let tall = layout_for(&theme, MAX_SCALE, Edge::Left, five).pill.height;
        assert!(tall > 728.0);
        let fitted = fit_scale(&theme, MAX_SCALE, Edge::Left, five, low);
        let height = layout_for(&theme, fitted, Edge::Left, five).pill.height;
        assert!(fitted < MAX_SCALE && height <= 728.0 && height > 700.0);
    }

    #[test]
    fn a_notch_dropped_on_a_bigger_monitor_grows_back_inside_it() {
        let theme = test_theme();
        let low = MonitorInfo {
            name: Some("baixa".into()),
            rect: rect(0, 0, 1366, 768),
            work: rect(0, 0, 1366, 728),
            scale: 1.0,
        };
        let big = MonitorInfo {
            name: Some("grande".into()),
            rect: rect(1366, 0, 2560, 1440),
            work: rect(1366, 0, 2560, 1400),
            scale: 1.0,
        };
        let spec = |m: &MonitorInfo| LayoutSpec {
            theme: theme.clone(),
            scale: MAX_SCALE,
            form: form(Shape::Pill, 5),
            work: Some(logical_work(m)),
        };
        let old = spec(&low).at(Edge::Left);
        let list = [low, big.clone()];
        // Solto perto da direita do monitor grande, abaixo do meio.
        let origin = (3800, 500);
        assert_eq!(monitor_of_window(origin, &old, &list), Some(1));
        let next = spec(&big);
        let settled = settle_with_edge(origin, &old, |e| next.at(e), &list, 24.0, true).unwrap();
        let l = next.at(settled.edge);
        assert!(l.pill.height > old.pill.height);
        let top = f64::from(settled.origin.1) + l.pill.y;
        assert!(top >= 0.0 && top + l.pill.height <= 1400.0);
    }
}
