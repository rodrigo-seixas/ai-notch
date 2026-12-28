// Máquina de aparecer e sumir do modo escondido (spec 004, research.md R4).
// Pura: o relógio e o comando que abre a região chegam de fora, para os
// testes controlarem o tempo. Só usa temporizadores de um disparo (FR-007).

export type Phase = "hidden" | "arming" | "showing" | "shown" | "leaving" | "hiding";

export interface RevealConfig {
  /** Tempo parado sobre o traço antes de aparecer (FR-004). */
  revealDelayMs: number;
  /** Tempo fora do notch e do card antes de sumir (FR-005). */
  hideDelayMs: number;
  /** Duração do efeito; 0 com "Nenhum" ou reduzir movimento (FR-014). */
  effectMs: number;
}

/** Com toque, o notch volta a ser traço 3 s depois do último toque nele. */
export const TOUCH_HOLD_MS = 3000;

export interface Timers {
  set(run: () => void, ms: number): number;
  clear(id: number): void;
}

export const browserTimers: Timers = {
  set: (run, ms) => window.setTimeout(run, ms),
  clear: (id) => window.clearTimeout(id),
};

export class RevealMachine {
  phase: Phase = "hidden";
  private timer: number | null = null;
  private inside = false;
  private hold = false;
  /// Último gesto foi toque: o sumiço espera `TOUCH_HOLD_MS`.
  private touch = false;
  /// Mostrado pelo atalho: não some sem o mouse (spec 004b, research.md R5).
  /// Separado de `hold`, que é do card.
  private shortcutHold = false;
  /// Conta os pedidos de região: a resposta de um pedido antigo é ignorada.
  private generation = 0;

  constructor(
    private config: RevealConfig,
    private timers: Timers,
    private emit: (phase: Phase) => void,
    private setRevealed: (revealed: boolean) => Promise<unknown>,
  ) {}

  configure(config: RevealConfig) {
    this.config = config;
  }

  /** Mouse ou caneta se mexendo sobre o traço: recomeça a espera. */
  stripMove() {
    this.inside = true;
    this.touch = false;
    if (this.phase !== "hidden" && this.phase !== "arming") return;
    this.go("arming");
    this.schedule(this.config.revealDelayMs, () => this.reveal());
  }

  /** Saiu do traço antes de aparecer. */
  stripLeave() {
    this.inside = false;
    // Depois de um toque o navegador manda `pointerleave`: não é saída.
    if (this.phase !== "arming" || this.touch) return;
    this.cancel();
    this.go("hidden");
  }

  /** Toque no traço: aparece na hora, sem a espera. */
  stripTouch() {
    this.touch = true;
    this.inside = false;
    if (this.phase === "hidden" || this.phase === "arming") {
      this.go("arming");
      this.reveal();
    } else {
      this.touchActivity();
    }
  }

  /** Toque no notch já à mostra: adia o sumiço. */
  touchActivity() {
    this.touch = true;
    this.inside = false;
    // Em `showing`, o fim do efeito já agenda o sumiço do toque.
    if (this.phase === "hidden" || this.phase === "arming" || this.phase === "showing") return;
    if (this.phase === "leaving" || this.phase === "hiding") this.go("shown");
    this.schedule(TOUCH_HOLD_MS, () => this.beginLeave(0));
  }

  /**
   * Atalho de teclado (spec 004b, research.md R5). Escondido ou sumindo:
   * aparece e fica até o atalho de novo ou o mouse entrar e sair. À mostra:
   * esconde já, mesmo com o card aberto. Devolve o que fez, para o App
   * fechar o card ao esconder.
   */
  shortcutToggle(): "show" | "hide" {
    this.touch = false;
    if (this.phase === "showing" || this.phase === "shown") {
      this.shortcutHold = false;
      this.hideNow();
      return "hide";
    }
    this.shortcutHold = true;
    if (this.phase === "hidden" || this.phase === "arming") {
      this.go("arming");
      this.reveal();
    } else if (this.phase === "leaving") {
      this.cancel();
      this.go("shown");
    } else {
      // `hiding`: a região ainda está aberta, só reverte o efeito.
      this.cancel();
      this.show();
    }
    return "show";
  }

  /** Mouse sobre o notch ou o card. */
  enter() {
    this.inside = true;
    // Depois do atalho, a regra normal volta quando o mouse passa por ele.
    this.shortcutHold = false;
    if (this.touch) {
      // Voltou ao mouse: o sumiço do toque não vale mais.
      this.touch = false;
      if (this.phase === "shown") this.cancel();
    }
    if (this.phase === "leaving") {
      this.cancel();
      this.go("shown");
    } else if (this.phase === "hiding") {
      // A região ainda está aberta: só reverte o efeito.
      this.cancel();
      this.show();
    }
  }

  /** Mouse saiu do notch e do card. */
  leave() {
    this.inside = false;
    if (this.touch) return;
    if (this.phase === "arming") {
      this.stripLeave();
      return;
    }
    if (this.phase === "showing" || this.phase === "shown") this.beginLeave(this.config.hideDelayMs);
  }

  /** Card aberto segura o notch à mostra (FR-005). */
  setHold(hold: boolean) {
    this.hold = hold;
    if (hold && (this.phase === "leaving" || this.phase === "hiding")) {
      this.cancel();
      this.show();
    } else if (!hold && this.phase === "shown") {
      if (this.touch) this.schedule(TOUCH_HOLD_MS, () => this.beginLeave(0));
      else if (!this.inside && !this.shortcutHold) this.beginLeave(this.config.hideDelayMs);
    }
  }

  /** O Rust voltou ao traço por fora (notch mostrado pelo menu, modo trocado). */
  reset() {
    this.cancel();
    this.generation += 1;
    this.inside = false;
    this.touch = false;
    this.shortcutHold = false;
    this.go("hidden");
    // Pedido idempotente: garante que a região não ficou aberta por um
    // evento atrasado ou um pedido que falhou.
    void this.setRevealed(false).catch(() => undefined);
  }

  dispose() {
    this.cancel();
    this.generation += 1;
  }

  private reveal() {
    this.cancel();
    const asked = ++this.generation;
    // Primeiro a região cresce, depois o efeito de entrada (research.md R4).
    void this.setRevealed(true).then(
      () => {
        if (asked !== this.generation) return;
        if (this.phase === "arming") this.show();
        // Saiu do traço enquanto a região abria: fecha de novo.
        else if (this.phase === "hidden") void this.setRevealed(false).catch(() => undefined);
      },
      () => {
        if (asked === this.generation) this.go("hidden");
      },
    );
  }

  private show() {
    this.go("showing");
    this.schedule(this.config.effectMs, () => {
      this.go("shown");
      if (this.touch && !this.hold) {
        this.schedule(TOUCH_HOLD_MS, () => this.beginLeave(0));
      } else if (!this.inside && !this.hold && !this.shortcutHold) {
        this.beginLeave(this.config.hideDelayMs);
      }
    });
  }

  private beginLeave(delay: number) {
    if (this.hold || this.shortcutHold) return;
    this.go("leaving");
    this.schedule(delay, () => this.hideNow());
  }

  /** Começa o efeito de saída já; no fim, volta ao traço. */
  private hideNow() {
    this.cancel();
    this.go("hiding");
    // O fim do efeito vem deste temporizador, não do CSS (`transitionend`
    // não chega quando a duração é 0).
    this.schedule(this.config.effectMs, () => {
      if (this.phase !== "hiding") return;
      this.generation += 1;
      this.go("hidden");
      void this.setRevealed(false).catch(() => undefined);
    });
  }

  private schedule(ms: number, run: () => void) {
    this.cancel();
    this.timer = this.timers.set(() => {
      this.timer = null;
      run();
    }, ms);
  }

  private cancel() {
    if (this.timer !== null) {
      this.timers.clear(this.timer);
      this.timer = null;
    }
  }

  private go(phase: Phase) {
    if (this.phase === phase) return;
    this.phase = phase;
    this.emit(phase);
  }
}
