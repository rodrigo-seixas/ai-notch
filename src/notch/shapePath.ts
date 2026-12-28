// Desenho da Gota (spec 006, research.md R3). A mesma conta de
// `placement::drop_geometry` no Rust, conferida pela tabela comum
// tests/fixtures/shape-drop-cases.json.
import type { Edge } from "./types";

/// Corpo e raio dos cantos de baixo, a partir do retângulo inteiro (largura
/// na borda, com os ombros), da altura e do raio dos ombros.
export function dropGeometry(width: number, height: number, shoulder: number) {
  const body = width - 2 * shoulder;
  return { body, radius: Math.max(0, Math.min(body / 2, height - shoulder)) };
}

const n = (v: number) => String(Math.round(v * 1000) / 1000);

/// Caminho SVG da Gota. Sai da borda da tela pelos ombros côncavos, desce
/// pelos lados do corpo e fecha embaixo com dois quartos de círculo ligados
/// por um trecho reto. Sem `closed`, o caminho não volta pela borda da
/// tela: é o traço da borda, que não aparece do lado da tela.
export function dropPath(
  width: number,
  height: number,
  shoulder: number,
  edge: Edge,
  closed: boolean,
): string {
  const f = shoulder;
  const { radius: r } = dropGeometry(width, height, f);
  const w = width;
  const h = height;
  const flip = edge === "bottom";
  const y = (v: number) => n(flip ? h - v : v);
  // No espelho, os arcos trocam de sentido.
  const cw = flip ? 0 : 1;
  const ccw = flip ? 1 : 0;
  const parts = [
    `M${n(0)},${y(0)}`,
    `A${n(f)},${n(f)} 0 0 ${cw} ${n(f)},${y(f)}`,
    `L${n(f)},${y(h - r)}`,
    `A${n(r)},${n(r)} 0 0 ${ccw} ${n(f + r)},${y(h)}`,
    `L${n(w - f - r)},${y(h)}`,
    `A${n(r)},${n(r)} 0 0 ${ccw} ${n(w - f)},${y(h - r)}`,
    `L${n(w - f)},${y(f)}`,
    `A${n(f)},${n(f)} 0 0 ${cw} ${n(w)},${y(0)}`,
  ];
  return parts.join(" ") + (closed ? " Z" : "");
}
