// Formato que o Rust entrega em `get_notch_state` (specs/002-notch-base/contracts/ipc.md).
import type { ProviderId } from "./provider";

export interface Theme {
  formatVersion: number;
  id: string;
  name: string;
  shape: Shape;
  /** Medidas do Cartão e da Gota (specs/006-formas-notch/data-model.md). */
  shapes: Shapes;
  /** `widthThree`: Pílula com 3 IAs (spec 010). */
  size: { width: number; height: number; widthThree?: number };
  cornerRadius: number;
  colors: { background: string; text: string; border: string };
  borderWidth: number;
  shadow: { x: number; y: number; blur: number; color: string } | null;
  font: { family: string; size: number; weight: number };
  opacity: number;
  showIcon: boolean;
  usage: Usage;
}

// Formas do notch (spec 006).
export type Shape = "pill" | "card" | "drop" | "punch" | "split" | "liquid";

export interface Shapes {
  card: { width: number; rowHeight: number; padding: number; cornerRadius: number };
  drop: { width: number; widthTwo: number; widthThree?: number; height: number; shoulderRadius: number };
  /** Formas com partes (spec 010): diâmetro ou largura de cada parte e o espaço. */
  punch: { size: number; gap: number };
  split: { size: number; gap: number };
  liquid: { size: number; gap: number };
}

// Seção `usage` do tema (specs/003-provedor-claude/contracts/theme-usage.md).
export interface Usage {
  colors: { normal: string; warning: string; critical: string; track: string };
  staleOpacity: number;
  warningAt: number;
  criticalAt: number;
  ringWidth: number;
  card: { background: string; text: string; muted: string; width: number; cornerRadius: number };
}

// Spec 004 (specs/004-visibilidade-notch/contracts/appearance-ipc.md).
export type VisibilityMode = "always" | "hover";
export type Edge = "top" | "bottom" | "left" | "right" | "free";

/// Laterais, com o notch na vertical (spec 014).
export const isSideEdge = (edge: Edge) => edge === "left" || edge === "right";
export type Effect = "none" | "fade" | "slide" | "zoom" | "blur" | "dissolve";

export interface VisibilityState {
  mode: VisibilityMode;
  edge: Edge;
  effect: Effect;
  effectMs: number;
  restOpacity: number;
  revealDelayMs: number;
  hideDelayMs: number;
  stripThickness: number;
  stripLength: number;
  stripColor: string;
  stripBorderColor: string;
}

export interface CardRect {
  x: number;
  y: number;
  width: number;
  height: number;
  side: "below" | "above" | "left" | "right";
}

export type WeekRing = "solid" | "dotted";

export interface NotchState {
  theme: Theme;
  scale: number;
  windowSize: { width: number; height: number };
  pill: { x: number; y: number; width: number; height: number; radius: number };
  margin: number;
  /** Forma efetiva e IAs no notch, de 1 a 4 (spec 006, data-model.md). */
  shape: Shape;
  rows: number;
  /** Traço do anel da semana (spec 013). */
  weekRing: WeekRing;
  /** IAs ligadas no notch, na ordem escolhida (spec 016). */
  providers: ProviderId[];
  card: CardRect | null;
  visibility: VisibilityState;
  /** Região aberta (notch inteiro); sempre `true` fora do modo escondido. */
  revealed: boolean;
}
