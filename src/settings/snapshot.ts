// Retrato das preferências editáveis ao abrir a tela e os passos para
// voltar a ele no Cancelar (spec 008, research.md R1). Função pura: a tela
// só executa os passos devolvidos.
import type { Effect, Shape, VisibilityMode, WeekRing } from "../notch/types";
import type { NotchProviderChoice, SettingsView } from "./types";

export interface Snapshot {
  visible: boolean;
  mode: VisibilityMode;
  shape: Shape;
  weekRing: WeekRing;
  effect: Effect;
  restOpacityPercent: number;
  scale: number;
  autostart: boolean;
  autoUpdate: boolean;
  hideInFullscreen: boolean;
  shortcut: string | null;
  /** IAs do notch e a ordem (spec 016). */
  notchProviders: NotchProviderChoice[];
}

export type UndoStep =
  | { kind: "visible"; value: boolean }
  | { kind: "mode"; value: VisibilityMode }
  | { kind: "shape"; value: Shape }
  | { kind: "weekRing"; value: WeekRing }
  | { kind: "effect"; value: Effect }
  | { kind: "opacity"; value: number }
  | { kind: "scale"; value: number }
  | { kind: "autostart"; value: boolean }
  | { kind: "autoUpdate"; value: boolean }
  | { kind: "hideInFullscreen"; value: boolean }
  | { kind: "shortcut"; value: string | null }
  | { kind: "notchProviders"; value: NotchProviderChoice[] };

export function takeSnapshot(view: SettingsView): Snapshot {
  return {
    visible: view.visible,
    mode: view.appearance.mode,
    shape: view.appearance.shape,
    weekRing: view.appearance.weekRing,
    effect: view.appearance.effect,
    restOpacityPercent: view.appearance.restOpacityPercent,
    scale: view.scale,
    autostart: view.autostart,
    autoUpdate: view.autoUpdate,
    hideInFullscreen: view.hideInFullscreen,
    shortcut: view.appearance.shortcut,
    notchProviders: view.notchProviders ?? [],
  };
}

/// Diferença de escala que conta como mudança (arredondamentos do Rust).
const SCALE_EPSILON = 1e-6;

/// Passos para voltar de `current` ao retrato, na ordem de research.md R1:
/// visível, modo e forma antes do tamanho, que muda o layout por último.
export function undoSteps(snapshot: Snapshot, current: Snapshot): UndoStep[] {
  const steps: UndoStep[] = [];
  if (current.visible !== snapshot.visible) steps.push({ kind: "visible", value: snapshot.visible });
  if (current.mode !== snapshot.mode) steps.push({ kind: "mode", value: snapshot.mode });
  if (current.shape !== snapshot.shape) steps.push({ kind: "shape", value: snapshot.shape });
  if (current.weekRing !== snapshot.weekRing) steps.push({ kind: "weekRing", value: snapshot.weekRing });
  if (current.effect !== snapshot.effect) steps.push({ kind: "effect", value: snapshot.effect });
  if (current.restOpacityPercent !== snapshot.restOpacityPercent)
    steps.push({ kind: "opacity", value: snapshot.restOpacityPercent });
  if (Math.abs(current.scale - snapshot.scale) > SCALE_EPSILON)
    steps.push({ kind: "scale", value: snapshot.scale });
  if (current.autostart !== snapshot.autostart) steps.push({ kind: "autostart", value: snapshot.autostart });
  if (current.autoUpdate !== snapshot.autoUpdate)
    steps.push({ kind: "autoUpdate", value: snapshot.autoUpdate });
  if (current.hideInFullscreen !== snapshot.hideInFullscreen)
    steps.push({ kind: "hideInFullscreen", value: snapshot.hideInFullscreen });
  if (current.shortcut !== snapshot.shortcut) steps.push({ kind: "shortcut", value: snapshot.shortcut });
  if (JSON.stringify(current.notchProviders) !== JSON.stringify(snapshot.notchProviders))
    steps.push({ kind: "notchProviders", value: snapshot.notchProviders });
  return steps;
}
