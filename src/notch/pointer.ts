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
///
/// Com o notch em pé numa lateral (spec 014, FR-006), as pontas são as de
/// cima e de baixo, e só o y importa.
export function classifyPress(x: number, pill: NotchState["pill"], vertical = false, y = 0): PressKind {
  const [pos, start, length] = vertical ? [y, pill.y, pill.height] : [x, pill.x, pill.width];
  const edge = Math.min(EDGE_INSIDE, length / 4);
  const atEnd = pos < start + edge || pos > start + length - edge;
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
  axis: Axis = "x",
): number {
  return Math.max(0, side * (point[axis] - center[axis])) / Math.max(halfWidth, 1);
}

/// Eixo do redimensionar: x na horizontal, y com o notch em pé (spec 014).
export type Axis = "x" | "y";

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
  /// Alguma escala provisória já foi enviada ao Rust.
  private provisional = false;
  private readonly initial: number;
  private readonly startDistance: number;
  private readonly side: 1 | -1;

  /// `halfWidth`: meia largura da pílula (meia altura em pé), em px de tela.
  constructor(
    private readonly center: Point,
    start: Point,
    private readonly halfWidth: number,
    private readonly startScale: number,
    private readonly setScale: SetScale,
    private readonly schedule: Schedule = (cb) => requestAnimationFrame(cb),
    private readonly cancel: Cancel = (h) => cancelAnimationFrame(h),
    private readonly axis: Axis = "x",
  ) {
    this.side = start[axis] >= center[axis] ? 1 : -1;
    this.startDistance = normalizedDistance(start, center, halfWidth, this.side, axis);
    this.latest = clampScale(startScale);
    this.sent = this.latest;
    this.initial = this.latest;
  }

  move(point: Point) {
    if (this.ended) return;
    const distance = normalizedDistance(point, this.center, this.halfWidth, this.side, this.axis);
    this.latest = scaleFromDistance(this.startScale, this.startDistance, distance);
    // Escala arredondada igual à última enviada: nada a fazer.
    if (this.latest === this.sent) return;
    if (this.pending === null) {
      this.pending = this.schedule(() => {
        this.pending = null;
        this.sent = this.latest;
        this.provisional = true;
        this.setScale(this.latest, false);
      });
    }
  }

  /// Solta, cancela ou perde a captura: uma única chamada final com commit.
  /// Um clique que não mudou nada não grava: com o notch reduzido para caber
  /// na tela, gravaria o tamanho reduzido por cima do escolhido (spec 021).
  end() {
    if (this.ended) return;
    this.ended = true;
    if (this.pending !== null) {
      this.cancel(this.pending);
      this.pending = null;
    }
    if (!this.provisional && this.latest === this.initial) return;
    this.setScale(this.latest, true);
  }
}
