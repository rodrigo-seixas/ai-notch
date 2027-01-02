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
  it("pontas e cantos redimensionam; meio, inclusive em cima e embaixo, arrasta", () => {
    // Pílula de x 10 a 210.
    expect(classifyPress(110, pill)).toBe("press"); // meio
    expect(classifyPress(5, pill)).toBe("resize"); // margem esquerda (qualquer altura: canto)
    expect(classifyPress(215, pill)).toBe("resize"); // margem direita
    expect(classifyPress(14, pill)).toBe("resize"); // ponta esquerda da pílula
    expect(classifyPress(205, pill)).toBe("resize"); // ponta direita da pílula
    expect(classifyPress(20, pill)).toBe("press"); // já fora da ponta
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
      100,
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

  it("só a distância horizontal conta, então a diagonal também redimensiona", () => {
    const center = { x: 0, y: 0 };
    expect(normalizedDistance({ x: 100, y: 0 }, center, 100, 1)).toBe(1);
    expect(normalizedDistance({ x: 150, y: 40 }, center, 100, 1)).toBe(1.5);
    expect(normalizedDistance({ x: -150, y: -40 }, center, 100, -1)).toBe(1.5);
  });

  it("passar do centro para o outro lado não volta a crescer", () => {
    const center = { x: 0, y: 0 };
    // Pegou pela direita e arrastou para a esquerda além do centro.
    expect(normalizedDistance({ x: -80, y: 0 }, center, 100, 1)).toBe(0);
    expect(normalizedDistance({ x: 80, y: 0 }, center, 100, -1)).toBe(0);
  });

  it("sessão: arrastar a ponta direita para a esquerda só diminui até o mínimo", () => {
    const sent: number[] = [];
    const session = new ResizeSession(
      { x: 0, y: 0 },
      { x: 100, y: 0 },
      100,
      1,
      (scale) => sent.push(scale),
      (cb) => {
        cb();
        return 0;
      },
      () => {},
    );
    for (const x of [80, 50, 20, 0, -50, -150, -300]) session.move({ x, y: 0 });
    session.end();
    // Nunca aumenta depois de diminuir.
    for (let i = 1; i < sent.length; i++) expect(sent[i]).toBeLessThanOrEqual(sent[i - 1]);
    expect(sent[sent.length - 1]).toBe(0.5);
  });

  it("sem mudança na escala arredondada, não chama o Rust", () => {
    const calls: Array<[number, boolean]> = [];
    const frames: Array<() => void> = [];
    const session = new ResizeSession(
      { x: 0, y: 0 },
      { x: 100, y: 0 },
      100,
      1,
      (scale, commit) => calls.push([scale, commit]),
      (cb) => frames.push(cb),
      () => {},
    );
    session.move({ x: 100.2, y: 0 });
    expect(frames).toHaveLength(0);
    session.end();
    // Nada mudou: nada é gravado (spec 021, FR-002).
    expect(calls).toEqual([]);
  });
});
