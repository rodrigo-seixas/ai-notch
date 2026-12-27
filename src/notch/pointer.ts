// Regras do ponteiro na janela do notch (specs/002-notch-base/research.md R2):
// apertar no meio e mover mais de 4 px arrasta; na margem, redimensiona pela
// distância do cursor ao centro, em coordenadas de tela. A distância é
// normalizada pela meia largura e pela meia altura da pílula, para a borda de
// cima e a lateral terem a mesma sensibilidade.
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

/// Distância ao centro em "meias pílulas": 1 = na borda, em qualquer lado.
export function normalizedDistance(point: Point, center: Point, half: Point): number {
  return Math.max(
    Math.abs(point.x - center.x) / Math.max(half.x, 1),
    Math.abs(point.y - center.y) / Math.max(half.y, 1),
  );
}

export type SetScale = (scale: number, commit: boolean) => void;
export type Schedule = (callback: () => void) => number;
export type Cancel = (handle: number) => void;

/// Sessão de redimensionar: no máximo uma chamada provisória por quadro e,
/// ao soltar, uma única chamada com `commit: true`.
export class ResizeSession {
  private pending: number | null = null;
  private latest: number;
  private sent: number;
  private ended = false;
  private readonly startDistance: number;

  /// `half`: meia largura e meia altura da pílula, em px de tela.
  constructor(
    private readonly center: Point,
    start: Point,
    private readonly half: Point,
    private readonly startScale: number,
    private readonly setScale: SetScale,
    private readonly schedule: Schedule = (cb) => requestAnimationFrame(cb),
    private readonly cancel: Cancel = (h) => cancelAnimationFrame(h),
  ) {
    this.startDistance = normalizedDistance(start, center, half);
    this.latest = clampScale(startScale);
    this.sent = this.latest;
  }

  move(point: Point) {
    if (this.ended) return;
    const distance = normalizedDistance(point, this.center, this.half);
    this.latest = scaleFromDistance(this.startScale, this.startDistance, distance);
    // Escala arredondada igual à última enviada: nada a fazer.
    if (this.latest === this.sent) return;
    if (this.pending === null) {
      this.pending = this.schedule(() => {
        this.pending = null;
        this.sent = this.latest;
        this.setScale(this.latest, false);
      });
    }
  }

  /// Solta, cancela ou perde a captura: uma única chamada final com commit.
  end() {
    if (this.ended) return;
    this.ended = true;
    if (this.pending !== null) {
      this.cancel(this.pending);
      this.pending = null;
    }
    this.setScale(this.latest, true);
  }
}
