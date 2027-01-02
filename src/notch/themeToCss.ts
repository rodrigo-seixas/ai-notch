// Converte o estado do notch nas variáveis CSS de
// specs/002-notch-base/contracts/theme-format.md (Mapeamento). É o único lugar
// do frontend que produz cores e medidas (princípio VII).
import { isSideEdge, type NotchState } from "./types";

export type NotchCssVars = Record<`--${"notch" | "ring" | "card"}-${string}`, string>;

const px = (value: number) => `${value}px`;

// O nome da fonte vem de um arquivo do usuário: tira aspas e barras para não
// quebrar a declaração CSS, e acrescenta a reserva.
function fontFamily(family: string): string {
  const clean = family.replace(/["\\;{}]/g, "").trim();
  return `"${clean}", "Segoe UI", sans-serif`;
}

/// Altura da região do traço, em px físicos (spec 004b, research.md R1).
export const STRIP_REGION_PX = 8;

/** Desfoque do efeito Desfoque, em px lógicos (spec 004b, research.md R6). */
export const BLUR_PX = 8;

/// Traço centralizado com `stripLength` × a largura da pílula, a mesma conta
/// do `strip_region` do Rust (tests/fixtures/strip-width-cases.json).
export function stripBox(pillX: number, pillWidth: number, length: number) {
  const width = pillWidth * length;
  return { left: pillX + (pillWidth - width) / 2, width };
}

/// Duração do efeito: 0 com "Nenhum" ou com reduzir movimento (FR-014).
export function revealDuration(state: NotchState, reducedMotion: boolean): number {
  const v = state.visibility;
  return reducedMotion || v.effect === "none" ? 0 : v.effectMs;
}

/** Card de detalhes 20% menor que o notch (pedido do Rodrigo, 01/01/2027).
 * Igual a `placement::CARD_SIZE` no Rust. */
export const CARD_SIZE = 0.8;

export function themeToCss(
  state: NotchState,
  devicePixelRatio = 1,
  reducedMotion = false,
): NotchCssVars {
  const { theme, scale, pill, margin, card, visibility } = state;
  const cardScale = scale * CARD_SIZE;
  // O traço desenhado nunca passa da região de 8 px físicos.
  const strip = stripBox(pill.x, pill.width, visibility.stripLength);
  // Na lateral, o traço fica em pé, na altura da forma (spec 014, R6).
  const side = isSideEdge(visibility.edge);
  const sideStrip = stripBox(pill.y, pill.height, visibility.stripLength);
  const stripMax = STRIP_REGION_PX / (devicePixelRatio > 0 ? devicePixelRatio : 1);
  const usage = theme.usage;
  const ringSize = Math.round(theme.size.height * scale * 0.6);
  const shadow = theme.shadow
    ? `${px(theme.shadow.x)} ${px(theme.shadow.y)} ${px(theme.shadow.blur)} ${theme.shadow.color}`
    : "none";
  return {
    "--notch-width": px(pill.width),
    "--notch-height": px(pill.height),
    "--notch-radius": px(pill.radius),
    "--notch-bg": theme.colors.background,
    "--notch-fg": theme.colors.text,
    "--notch-border-color": theme.colors.border,
    "--notch-border-width": px(theme.borderWidth),
    "--notch-shadow": shadow,
    "--notch-font-family": fontFamily(theme.font.family),
    "--notch-font-size": px(theme.font.size * scale),
    "--notch-font-weight": String(theme.font.weight),
    // Opacidade em repouso (spec 004, FR-015): o padrão do tema já vem
    // arredondado e limitado a 30%-100% pelo Rust.
    "--notch-opacity": String(visibility.restOpacity),
    "--notch-icon-display": theme.showIcon ? "inline-block" : "none",
    "--notch-icon-size": px(Math.round(theme.font.size * scale * 1.25)),
    "--notch-gap": px(Math.round(theme.font.size * scale * 0.5)),
    "--notch-margin": px(margin),
    "--notch-x": px(pill.x),
    "--notch-y": px(pill.y),
    // Anel e card (specs/003-provedor-claude/contracts/theme-usage.md).
    "--ring-normal": usage.colors.normal,
    "--ring-warning": usage.colors.warning,
    "--ring-critical": usage.colors.critical,
    "--ring-track": usage.colors.track,
    "--ring-stale-opacity": String(usage.staleOpacity),
    "--ring-width": px(usage.ringWidth * scale),
    // Anel e ícone iguais em todas as formas (spec 015, FR-002): vêm da
    // altura do tema, não da forma. O ícone é metade do anel (13 px em 100%).
    "--ring-size": px(ringSize),
    "--notch-logo-size": px(Math.round(ringSize / 2)),
    // Cartão (specs/006-formas-notch/contracts/theme-shapes.md).
    "--notch-card-row-height": px(Math.round(theme.shapes.card.rowHeight * scale)),
    "--notch-card-padding": px(Math.round(theme.shapes.card.padding * scale)),
    "--notch-card-radius": px(theme.shapes.card.cornerRadius * scale),
    // Gota: ombros e sombra do desenho (o SVG não tem box-shadow).
    "--notch-drop-shoulder": px(state.shape === "drop" ? theme.shapes.drop.shoulderRadius * scale : 0),
    "--notch-drop-shadow": shadow === "none" ? "none" : `drop-shadow(${shadow})`,
    // Líquido (spec 010): vai depois do url() do filtro, onde "none" não vale.
    "--notch-parts-shadow": shadow === "none" ? "drop-shadow(0 0 0 transparent)" : `drop-shadow(${shadow})`,
    "--card-bg": usage.card.background,
    "--card-fg": usage.card.text,
    "--card-muted": usage.card.muted,
    // O card nunca é mais largo que a janela fechada (research.md R11), que
    // tem no mínimo a largura mínima do card (spec 006, research.md R8).
    // O card é 20% menor que o notch (CARD_SIZE, igual ao Rust); o notch não muda.
    "--card-width": px(card ? card.width : Math.min(Math.round(usage.card.width * cardScale), state.windowSize.width)),
    "--card-radius": px(Math.round(usage.card.cornerRadius * cardScale)),
    "--card-font-size": px(Math.round(theme.font.size * cardScale * 0.92)),
    "--card-padding": px(Math.round(12 * cardScale)),
    "--card-title-size": px(Math.round(theme.font.size * cardScale)),
    "--card-gap": px(Math.round(theme.font.size * cardScale * 0.5)),
    "--card-bar-width": px(usage.ringWidth * cardScale),
    // Modo escondido (specs/004-visibilidade-notch/contracts/theme-visibility.md).
    "--notch-strip-thickness": px(Math.min(visibility.stripThickness * scale, stripMax)),
    "--notch-strip-color": visibility.stripColor,
    "--notch-strip-left": px(strip.left),
    "--notch-strip-width": px(strip.width),
    "--notch-strip-top": px(side ? sideStrip.left : pill.y),
    "--notch-strip-height": px(side ? sideStrip.width : 0),
    "--notch-strip-border": visibility.stripBorderColor,
    // Borda de 1 px físico, para ficar fina em qualquer DPI.
    "--notch-strip-border-width": px(1 / (devicePixelRatio > 0 ? devicePixelRatio : 1)),
    // Cantos do lado de fora tão redondos quanto o traço é grosso.
    "--notch-strip-radius": px(Math.min(visibility.stripThickness * scale, stripMax)),
    "--notch-reveal-duration": `${revealDuration(state, reducedMotion)}ms`,
    "--notch-blur": `${BLUR_PX}px`,
    "--card-x": px(card ? card.x : 0),
    "--card-y": px(card ? card.y : 0),
  };
}

/// Aplica as variáveis no elemento raiz do documento.
export function applyCssVars(vars: NotchCssVars, target: HTMLElement = document.documentElement) {
  for (const [name, value] of Object.entries(vars)) {
    target.style.setProperty(name, value);
  }
}
