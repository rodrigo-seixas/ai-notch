// Efeito Dissolver (spec 009, research.md R1 e R2): um filtro SVG de ruído
// com limiar. O progresso p vai de 0 (escondido) a 1 (inteiro); o limiar
// sobe conforme p cai, e cada vez menos grãos passam.

/** Inclinação do limiar: alta para os grãos terem borda seca. */
export const DISSOLVE_SLOPE = 16;
/** Faixa do ruído que o limiar percorre (o fractalNoise fica perto de 0,5). */
const LOW = 0.2;
const HIGH = 0.8;

/** `intercept` do feFuncA para o progresso p (0 a 1). */
export function dissolveIntercept(p: number): number {
  const clamped = Math.min(1, Math.max(0, Number.isFinite(p) ? p : 1));
  const threshold = HIGH - (HIGH - LOW) * clamped;
  return -DISSOLVE_SLOPE * threshold;
}

export interface FrameClock {
  now(): number;
  frame(callback: () => void): number;
  cancel(id: number): void;
}

export const browserClock: FrameClock = {
  now: () => performance.now(),
  frame: (callback) => requestAnimationFrame(callback),
  cancel: (id) => cancelAnimationFrame(id),
};

/**
 * Leva o progresso até o alvo. Uma inversão no meio parte do ponto atual,
 * com o tempo proporcional ao caminho que falta (FR-004). Duração zero vai
 * direto ao fim (reduzir movimento, FR-005).
 */
export class DissolveAnimator {
  progress: number;
  private id: number | null = null;

  constructor(
    private readonly clock: FrameClock,
    initial: number,
  ) {
    this.progress = initial;
  }

  get running(): boolean {
    return this.id !== null;
  }

  to(target: number, durationMs: number, onFrame: (p: number) => void, onEnd: () => void) {
    this.stop();
    const from = this.progress;
    const total = Math.max(0, durationMs) * Math.abs(target - from);
    if (total <= 0) {
      this.progress = target;
      onFrame(target);
      onEnd();
      return;
    }
    const start = this.clock.now();
    const step = () => {
      const t = Math.min(1, (this.clock.now() - start) / total);
      this.progress = from + (target - from) * t;
      onFrame(this.progress);
      if (t < 1) {
        this.id = this.clock.frame(step);
      } else {
        this.id = null;
        onEnd();
      }
    };
    onFrame(from);
    this.id = this.clock.frame(step);
  }

  stop() {
    if (this.id !== null) this.clock.cancel(this.id);
    this.id = null;
  }
}
