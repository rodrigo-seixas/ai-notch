// Regras do ponteiro na janela do notch (specs/002-notch-base/research.md R2 e
// FR-023): as pontas da pílula (laterais e cantos) redimensionam; o resto,
// inclusive o meio das bordas de cima e de baixo, arrasta depois de 4 px. A
// escala segue a distância horizontal do cursor ao centro, em coordenadas de
// tela, em relação à meia largura da pílula.
import type { NotchState } from "./types";

export const DRAG_THRESHOLD = 4;
/// Quanto da ponta da pílula, além da margem, também redimensiona (px).
export const EDGE_INSIDE = 8;
export const MIN_SCALE = 0.5;
export const MAX_SCALE = 2;

export type PressKind = "press" | "resize";

/// Região sob o cursor: as pontas (margem lateral, cantos e os primeiros
/// px da pílula) redimensionam; o resto arrasta. Só o x importa, para os
/// cantos e a diagonal também redimensionarem.
export function classifyPress(x: number, pill: NotchState["pill"]): PressKind {
  const edge = Math.min(EDGE_INSIDE, pill.width / 4);
  const atEnd = x < pill.x + edge || x > pill.x + pill.width - edge;
  return atEnd ? "resize" : "press";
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

/// Distância horizontal ao centro em "meias larguras", medida para o lado
/// da ponta que foi pega (`side`: 1 = direita, -1 = esquerda). 1 = na ponta
/// da pílula; passar do centro para o outro lado conta como 0 (tamanho
/// mínimo), em vez de voltar a crescer.
export function normalizedDistance(
  point: Point,
  center: Point,
  halfWidth: number,
  side: 1 | -1,
): number {
  return Math.max(0, side * (point.x - center.x)) / Math.max(halfWidth, 1);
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
  private readonly side: 1 | -1;

  /// `halfWidth`: meia largura da pílula, em px de tela.
  constructor(
    private readonly center: Point,
    start: Point,
    private readonly halfWidth: number,
    private readonly startScale: number,
    private readonly setScale: SetScale,
    private readonly schedule: Schedule = (cb) => requestAnimationFrame(cb),
    private readonly cancel: Cancel = (h) => cancelAnimationFrame(h),
  ) {
    this.side = start.x >= center.x ? 1 : -1;
    this.startDistance = normalizedDistance(start, center, halfWidth, this.side);
    this.latest = clampScale(startScale);
    this.sent = this.latest;
  }

  move(point: Point) {
    if (this.ended) return;
    const distance = normalizedDistance(point, this.center, this.halfWidth, this.side);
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
