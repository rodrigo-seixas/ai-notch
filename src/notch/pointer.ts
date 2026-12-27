// Regras do ponteiro na janela do notch (specs/002-notch-base/research.md R2):
// apertar no meio e mover mais de 4 px arrasta; na margem, redimensiona pela
// distância do cursor ao centro, em coordenadas de tela.
import type { NotchState } from "./types";

export const DRAG_THRESHOLD = 4;
export const MIN_SCALE = 0.5;
export const MAX_SCALE = 2;

export type PressKind = "press" | "resize";

/// Onde o botão foi apertado: dentro da pílula ou na margem em volta.
export function classifyPress(x: number, y: number, pill: NotchState["pill"]): PressKind {
  const inside =
    x >= pill.x && x <= pill.x + pill.width && y >= pill.y && y <= pill.y + pill.height;
  return inside ? "press" : "resize";
}

/// Movimento suficiente para virar arraste (menos que isso é clique sem efeito).
export function isDrag(dx: number, dy: number): boolean {
  return Math.hypot(dx, dy) > DRAG_THRESHOLD;
}

export function clampScale(scale: number): number {
  if (!Number.isFinite(scale)) return 1;
  return Math.round(Math.min(MAX_SCALE, Math.max(MIN_SCALE, scale)) * 100) / 100;
}

/// Escala nova pela razão entre a distância atual e a inicial ao centro. A
/// proporção do tema se mantém porque a escala vale para os dois eixos.
export function scaleFromDistance(startScale: number, startDistance: number, distance: number) {
  if (startDistance <= 0) return clampScale(startScale);
  return clampScale((startScale * distance) / startDistance);
}

export interface Point {
  x: number;
  y: number;
}

export type SetScale = (scale: number, commit: boolean) => void;
export type Schedule = (callback: () => void) => number;
export type Cancel = (handle: number) => void;

/// Sessão de redimensionar: no máximo uma chamada provisória por quadro e,
/// ao soltar, uma única chamada com `commit: true`.
export class ResizeSession {
  private pending: number | null = null;
  private latest: number;
  private readonly startDistance: number;

  constructor(
    private readonly center: Point,
    start: Point,
    private readonly startScale: number,
    private readonly setScale: SetScale,
    private readonly schedule: Schedule = (cb) => requestAnimationFrame(cb),
    private readonly cancel: Cancel = (h) => cancelAnimationFrame(h),
  ) {
    this.startDistance = Math.hypot(start.x - center.x, start.y - center.y);
    this.latest = clampScale(startScale);
  }

  move(point: Point) {
    const distance = Math.hypot(point.x - this.center.x, point.y - this.center.y);
    this.latest = scaleFromDistance(this.startScale, this.startDistance, distance);
    if (this.pending === null) {
      this.pending = this.schedule(() => {
        this.pending = null;
        this.setScale(this.latest, false);
      });
    }
  }

  end() {
    if (this.pending !== null) {
      this.cancel(this.pending);
      this.pending = null;
    }
    this.setScale(this.latest, true);
  }
}
