import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { dropGeometry, dropPath } from "./shapePath";

// Mesma tabela que o Rust confere em placement.rs (spec 006, research.md R3).
const table = JSON.parse(
  readFileSync(join(__dirname, "..", "..", "tests/fixtures/shape-drop-cases.json"), "utf8"),
) as {
  cases: {
    name: string;
    edge: "top" | "bottom";
    expected: { edgeWidth: number; height: number; shoulder: number; bodyWidth: number; radius: number; tipY: number };
  }[];
};

/// Pontos finais de cada comando do caminho.
function ends(d: string): [number, number][] {
  return d
    .split(/(?=[MLA])/)
    .map((c) => c.replace(/[MLAZ]/g, " ").trim().split(/[ ,]+/).slice(-2).map(Number) as [number, number]);
}

describe("medidas da Gota", () => {
  it.each(table.cases)("$name", ({ edge, expected: e }) => {
    const g = dropGeometry(e.edgeWidth, e.height, e.shoulder);
    expect(g.body).toBeCloseTo(e.bodyWidth, 6);
    expect(g.radius).toBeCloseTo(e.radius, 6);
    const points = ends(dropPath(e.edgeWidth, e.height, e.shoulder, edge, true));
    // Começa e termina na borda da tela, nas pontas dos ombros.
    const edgeY = edge === "top" ? 0 : e.height;
    expect(points[0]).toEqual([0, edgeY]);
    expect(points.at(-1)).toEqual([e.edgeWidth, edgeY]);
    // A ponta encosta no lado oposto à borda.
    const tip = points.filter(([, y]) => Math.abs(y - e.tipY) < 1e-3);
    expect(tip.length).toBeGreaterThanOrEqual(2);
    for (const [x, y] of points) {
      expect(x).toBeGreaterThanOrEqual(0);
      expect(x).toBeLessThanOrEqual(e.edgeWidth);
      expect(y).toBeGreaterThanOrEqual(0);
      expect(y).toBeLessThanOrEqual(e.height);
    }
  });

  it("a borda não passa pelo lado da tela: o traço é aberto, o fundo é fechado", () => {
    expect(dropPath(96, 40, 10, "top", true).endsWith("Z")).toBe(true);
    expect(dropPath(96, 40, 10, "top", false)).not.toMatch(/Z/);
  });

  it("na base, os arcos trocam de sentido (espelho)", () => {
    const top = dropPath(96, 40, 10, "top", true);
    const bottom = dropPath(96, 40, 10, "bottom", true);
    expect(top).toContain("A10,10 0 0 1 10,10");
    expect(bottom).toContain("A10,10 0 0 0 10,30");
  });
});
