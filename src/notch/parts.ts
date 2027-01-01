// Formas com uma parte por IA e regra de quantas IAs aparecem (spec 010,
// research.md R1 e R4). A conta das partes é a mesma de
// `placement::parts_geometry` e `part_rects` no Rust
// (tests/fixtures/shape-parts-cases.json).
import type { ProviderId, ProviderSnapshot } from "./provider";
import type { Shape, Theme } from "./types";

/** IAs que as formas mostram: todas as do app, sem "+N" (pedido do Rodrigo, 01/01/2027). */
export const MAX_SHOWN = 4;

export type PartsShape = "punch" | "split" | "liquid";

export function hasParts(shape: Shape): shape is PartsShape {
  return shape === "punch" || shape === "split" || shape === "liquid";
}

export interface PartsGeometry {
  parts: number;
  partWidth: number;
  height: number;
  gap: number;
  width: number;
  xs: number[];
}

/** Medidas das partes a partir do tema, como o Rust. */
export function partsGeometry(theme: Theme, scale: number, shape: PartsShape, rows: number): PartsGeometry {
  const n = Math.min(Math.max(rows, 1), MAX_SHOWN);
  const s = theme.shapes[shape];
  const height = shape === "punch" ? s.size : theme.size.height;
  const partWidth = Math.round(s.size * scale);
  const gap = Math.round(s.gap * scale);
  return {
    parts: n,
    partWidth,
    height: Math.round(height * scale),
    gap,
    width: n * partWidth + (n - 1) * gap,
    xs: partXs(n * partWidth + (n - 1) * gap, n, gap),
  };
}

/** Início de cada parte dentro da largura da forma. */
export function partXs(width: number, parts: number, gap: number): number[] {
  const n = Math.max(1, parts);
  const w = (width - (n - 1) * gap) / n;
  return Array.from({ length: n }, (_, i) => i * (w + gap));
}

/** Espaço entre as partes, como o Rust arredonda. */
export function partsGap(theme: Theme, scale: number, shape: PartsShape): number {
  return Math.round(theme.shapes[shape].gap * scale);
}

/**
 * O que a forma mostra: até 4 IAs, todas (v0.17.0; antes, até 3). Com mais,
 * as 3 de maior uso entre as que têm anel e "+N" para as outras.
 */
export function shownProviders(
  snapshots: ProviderSnapshot[],
  ids: ProviderId[],
): { shown: ProviderId[]; more: number } {
  if (ids.length <= MAX_SHOWN) return { shown: ids, more: 0 };
  const usage = (id: ProviderId) => snapshots.find((x) => x.provider === id)?.ring?.percent ?? -1;
  // Estável: em empate, fica a ordem do notch.
  const top = [...ids].sort((a, b) => usage(b) - usage(a)).slice(0, MAX_SHOWN - 1);
  return { shown: ids.filter((id) => top.includes(id)), more: ids.length - top.length };
}
