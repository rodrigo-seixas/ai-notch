// Espelho de `SettingsView` em src-tauri/src/settings_window.rs
// (specs/002-notch-base/contracts/settings.md).
import type { ProviderId, ProviderSnapshot } from "../notch/provider";
import type { Edge, Effect, NotchState, Shape, VisibilityMode, WeekRing } from "../notch/types";

export interface UpdateView {
  label: string;
  enabled: boolean;
}

export interface SettingsView {
  version: string;
  visible: boolean;
  scalePercent: number;
  /** Escala exata, para o Cancelar (spec 008). */
  scale: number;
  /** Escala do 100% mostrado (o padrão, 1,15). */
  defaultScale: number;
  canGrow: boolean;
  canShrink: boolean;
  isDefaultSize: boolean;
  /** Tamanho na tela quando o escolhido não cabe nela, em % (spec 021). */
  fittedPercent?: number | null;
  autostart: boolean;
  /** Busca automática de atualizações (spec 007). */
  autoUpdate: boolean;
  /** Esconder com um app em tela cheia (spec 022). */
  hideInFullscreen: boolean;
  warnings: string[];
  update: UpdateView | null;
  /** Claude, Codex e Grok, nessa ordem (spec 005, FR-016; spec 012). */
  providers: ProviderSnapshot[];
  /** IAs na ordem do notch e se aparecem (spec 016). */
  notchProviders: NotchProviderChoice[];
  /** Seção "Aparência" (spec 004, contracts/appearance-ipc.md). */
  appearance: {
    mode: VisibilityMode;
    edge: Edge;
    effect: Effect;
    restOpacityPercent: number;
    /** FR-017: percentual ou anel abaixo do contraste mínimo. */
    lowContrast: boolean;
    /** Atalho no texto canônico "Ctrl+Alt+N" (spec 004b, contracts/shortcut-ipc.md). */
    shortcut: string | null;
    /** invalid: fora das regras; refused: a combinação nova está em uso (o
     * anterior continua); in_use: o atalho salvo não está funcionando. */
    shortcutError: "in_use" | "refused" | "invalid" | null;
    /** Forma escolhida, ou a do tema (spec 006, contracts/shape-ipc.md). */
    shape: Shape;
    /** Formas oferecidas, na ordem. */
    shapes: { id: Shape; name: string }[];
    /** Gota escolhida com o notch solto: mostrar o aviso. */
    shapeHint: boolean;
    /** Traço do anel da semana (spec 013). */
    weekRing: WeekRing;
  };
  /** Notch da pré-visualização ao vivo (spec 015); null sem o notch. */
  preview: NotchState | null;
}

export const SETTINGS_CHANGED = "settings://changed";

/** Uma IA na lista do notch (spec 016). */
export interface NotchProviderChoice {
  id: ProviderId;
  shown: boolean;
}
