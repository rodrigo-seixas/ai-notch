// Fundo da Gota (spec 006, research.md R3): um SVG atrás do conteúdo, com o
// fundo, a borda e a sombra do tema. A borda não é desenhada do lado da tela.
import { dropPath } from "./shapePath";
import type { Edge } from "./types";

interface DropShapeProps {
  width: number;
  height: number;
  shoulder: number;
  edge: Edge;
}

export function DropShape({ width, height, shoulder, edge }: DropShapeProps) {
  return (
    <svg
      className="notch__drop"
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
    >
      <path className="notch__drop-fill" d={dropPath(width, height, shoulder, edge, true)} />
      <path className="notch__drop-stroke" d={dropPath(width, height, shoulder, edge, false)} />
    </svg>
  );
}
