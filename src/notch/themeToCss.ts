// Converte o estado do notch nas variáveis CSS de
// specs/002-notch-base/contracts/theme-format.md (Mapeamento). É o único lugar
// do frontend que produz cores e medidas (princípio VII).
import type { NotchState } from "./types";

export type NotchCssVars = Record<`--notch-${string}`, string>;

const px = (value: number) => `${value}px`;

// O nome da fonte vem de um arquivo do usuário: tira aspas e barras para não
// quebrar a declaração CSS, e acrescenta a reserva.
function fontFamily(family: string): string {
  const clean = family.replace(/["\\;{}]/g, "").trim();
  return `"${clean}", "Segoe UI", sans-serif`;
}

export function themeToCss(state: NotchState): NotchCssVars {
  const { theme, scale, pill, margin } = state;
  const shadow = theme.shadow
    ? `${px(theme.shadow.x)} ${px(theme.shadow.y)} ${px(theme.shadow.blur)} ${theme.shadow.color}`
    : "none";
  return {
    "--notch-width": px(pill.width),
    "--notch-height": px(pill.height),
    "--notch-radius": px(theme.cornerRadius * scale),
    "--notch-bg": theme.colors.background,
    "--notch-fg": theme.colors.text,
    "--notch-border-color": theme.colors.border,
    "--notch-border-width": px(theme.borderWidth),
    "--notch-shadow": shadow,
    "--notch-font-family": fontFamily(theme.font.family),
    "--notch-font-size": px(theme.font.size * scale),
    "--notch-font-weight": String(theme.font.weight),
    "--notch-opacity": String(theme.opacity),
    "--notch-icon-display": theme.showIcon ? "inline-block" : "none",
    "--notch-icon-size": px(Math.round(theme.font.size * scale * 1.25)),
    "--notch-gap": px(Math.round(theme.font.size * scale * 0.5)),
    "--notch-margin": px(margin),
  };
}

/// Aplica as variáveis no elemento raiz do documento.
export function applyCssVars(vars: NotchCssVars, target: HTMLElement = document.documentElement) {
  for (const [name, value] of Object.entries(vars)) {
    target.style.setProperty(name, value);
  }
}
