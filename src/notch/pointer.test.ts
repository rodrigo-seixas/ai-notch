import { describe, expect, it } from "vitest";
import {
  ResizeSession,
  classifyPress,
  clampScale,
  isDrag,
  normalizedDistance,
  scaleFromDistance,
} from "./pointer";
import { defaultState } from "./fixtures";

const pill = defaultState.pill; // x 10, y 10, 200 x 36

describe("classificação do aperto", () => {
  it("no meio da pílula é aperto; na margem é redimensionar", () => {
    expect(classifyPress(100, 28, pill)).toBe("press");
    expect(classifyPress(5, 28, pill)).toBe("resize");
    expect(classifyPress(100, 50, pill)).toBe("resize");
    expect(classifyPress(215, 2, pill)).toBe("resize");
  });

  it("mais de 4 px vira arraste; menos é clique sem efeito", () => {
    expect(isDrag(3, 0)).toBe(false);
    expect(isDrag(2, 3)).toBe(false);
    expect(isDrag(5, 0)).toBe(true);
    expect(isDrag(3, 4)).toBe(true); // 5 px na diagonal
    expect(isDrag(4, 4)).toBe(true);
  });
});

describe("escala pela distância ao centro", () => {
  it("dobra a distância, dobra a escala, com limites e arredondamento", () => {
    expect(scaleFromDistance(1, 100, 150)).toBe(1.5);
    expect(scaleFromDistance(1, 100, 500)).toBe(2);
    expect(scaleFromDistance(1, 100, 10)).toBe(0.5);
    expect(scaleFromDistance(1, 100, 123.456)).toBe(1.23);
    expect(clampScale(Number.NaN)).toBe(1);
  });

  it("no máximo uma chamada provisória por quadro e uma final com commit", () => {
    const calls: Array<[number, boolean]> = [];
    const frames: Array<() => void> = [];
    let cancelled = 0;
    const session = new ResizeSession(
      { x: 0, y: 0 },
      { x: 100, y: 0 },
      { x: 100, y: 18 },
      1,
      (scale, commit) => calls.push([scale, commit]),
      (cb) => frames.push(cb),
      () => cancelled++,
    );
    session.move({ x: 110, y: 0 });
    session.move({ x: 120, y: 0 });
    session.move({ x: 130, y: 0 });
    expect(frames).toHaveLength(1);
    frames[0]();
    expect(calls).toEqual([[1.3, false]]);

    session.move({ x: 150, y: 0 });
    session.end();
    expect(cancelled).toBe(1);
    expect(calls).toEqual([
      [1.3, false],
      [1.5, true],
    ]);
    // Um segundo fim (pointerup depois de perder a captura) não repete o commit.
    session.end();
    session.move({ x: 190, y: 0 });
    expect(calls).toHaveLength(2);
  });

  it("borda de cima e lateral têm a mesma sensibilidade", () => {
    const center = { x: 0, y: 0 };
    const half = { x: 100, y: 18 };
    expect(normalizedDistance({ x: 100, y: 0 }, center, half)).toBe(1);
    expect(normalizedDistance({ x: 0, y: 18 }, center, half)).toBe(1);
    // Deslizar ao longo da borda de cima não muda a escala.
    expect(normalizedDistance({ x: 50, y: 18 }, center, half)).toBe(1);
  });

  it("sem mudança na escala arredondada, não chama o Rust", () => {
    const calls: Array<[number, boolean]> = [];
    const frames: Array<() => void> = [];
    const session = new ResizeSession(
      { x: 0, y: 0 },
      { x: 100, y: 0 },
      { x: 100, y: 18 },
      1,
      (scale, commit) => calls.push([scale, commit]),
      (cb) => frames.push(cb),
      () => {},
    );
    session.move({ x: 100.2, y: 0 });
    expect(frames).toHaveLength(0);
    session.end();
    expect(calls).toEqual([[1, true]]);
  });
});
