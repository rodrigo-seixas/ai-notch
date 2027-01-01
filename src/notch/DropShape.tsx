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
  // Nas laterais (spec 016), a Gota em pé é a deitada com x e y trocados: a
  // esquerda faz o papel do topo; a direita, o da base.
  const side = edge === "left" || edge === "right";
  const [w, h] = side ? [height, width] : [width, height];
  const asEdge: Edge = side ? (edge === "right" ? "bottom" : "top") : edge;
  const transform = side ? "matrix(0 1 1 0 0 0)" : undefined;
  return (
    <svg
      className="notch__drop"
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      aria-hidden="true"
    >
      <path className="notch__drop-fill" transform={transform} d={dropPath(w, h, shoulder, asEdge, true)} />
      <path className="notch__drop-stroke" transform={transform} d={dropPath(w, h, shoulder, asEdge, false)} />
    </svg>
  );
}
