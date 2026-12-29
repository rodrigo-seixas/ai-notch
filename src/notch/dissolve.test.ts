import { describe, expect, it } from "vitest";
import { DISSOLVE_SLOPE, DissolveAnimator, dissolveIntercept, type FrameClock } from "./dissolve";

function fakeClock() {
  let time = 0;
  let next = 1;
  const queue = new Map<number, () => void>();
  const clock: FrameClock = {
    now: () => time,
    frame: (cb) => {
      queue.set(next, cb);
      return next++;
    },
    cancel: (id) => void queue.delete(id),
  };
  const advance = (ms: number) => {
    time += ms;
    const pending = [...queue.values()];
    queue.clear();
    pending.forEach((cb) => cb());
  };
  return { clock, advance, pending: () => queue.size };
}

describe("dissolveIntercept", () => {
  it("inteiro deixa passar todo o ruído; escondido, nenhum", () => {
    // alfa = slope × ruído + intercept; o fractalNoise fica entre ~0,3 e ~0,7.
    expect(DISSOLVE_SLOPE * 0.3 + dissolveIntercept(1)).toBeGreaterThanOrEqual(1);
    expect(DISSOLVE_SLOPE * 0.7 + dissolveIntercept(0)).toBeLessThanOrEqual(0);
    expect(dissolveIntercept(0.5)).toBeCloseTo(-DISSOLVE_SLOPE * 0.5);
  });

  it("valores fora da faixa ficam nos limites", () => {
    expect(dissolveIntercept(2)).toBe(dissolveIntercept(1));
    expect(dissolveIntercept(-1)).toBe(dissolveIntercept(0));
    expect(dissolveIntercept(Number.NaN)).toBe(dissolveIntercept(1));
  });
});

describe("DissolveAnimator", () => {
  it("vai de 0 a 1 na duração e para o laço no fim", () => {
    const { clock, advance, pending } = fakeClock();
    const anim = new DissolveAnimator(clock, 0);
    const seen: number[] = [];
    let ended = 0;
    anim.to(1, 320, (p) => seen.push(p), () => ended++);
    expect(anim.running).toBe(true);
    advance(160);
    expect(anim.progress).toBeCloseTo(0.5);
    advance(160);
    expect(anim.progress).toBe(1);
    expect(ended).toBe(1);
    expect(anim.running).toBe(false);
    expect(pending()).toBe(0);
    expect(seen[0]).toBe(0);
    expect(seen.at(-1)).toBe(1);
  });

  it("inversão no meio parte do ponto atual, com o tempo do caminho que falta (FR-004)", () => {
    const { clock, advance } = fakeClock();
    const anim = new DissolveAnimator(clock, 1);
    anim.to(0, 320, () => {}, () => {});
    advance(80);
    expect(anim.progress).toBeCloseTo(0.75);
    let ended = false;
    const seen: number[] = [];
    anim.to(1, 320, (p) => seen.push(p), () => (ended = true));
    expect(seen[0]).toBeCloseTo(0.75);
    advance(79);
    expect(ended).toBe(false);
    advance(1);
    expect(ended).toBe(true);
    expect(anim.progress).toBe(1);
  });

  it("duração zero vai direto ao fim, sem laço (FR-005)", () => {
    const { clock, pending } = fakeClock();
    const anim = new DissolveAnimator(clock, 1);
    const seen: number[] = [];
    let ended = false;
    anim.to(0, 0, (p) => seen.push(p), () => (ended = true));
    expect(seen).toEqual([0]);
    expect(ended).toBe(true);
    expect(pending()).toBe(0);
  });

  it("stop cancela o quadro pendente", () => {
    const { clock, pending } = fakeClock();
    const anim = new DissolveAnimator(clock, 0);
    anim.to(1, 320, () => {}, () => {});
    anim.stop();
    expect(pending()).toBe(0);
    expect(anim.running).toBe(false);
  });
});
