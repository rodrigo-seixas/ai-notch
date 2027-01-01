// Busca o estado do notch no Rust e aplica o tema como variáveis CSS. O tamanho
// da janela e da pílula chega pronto: o frontend não recalcula medidas.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Notch, notchProviders } from "./notch/Notch";
import { UsageCard } from "./notch/UsageCard";
import {
  PROVIDER_CHANGED,
  find,
  mergeSnapshot,
  type ProviderId,
  type ProviderSnapshot,
} from "./notch/provider";
import { ResizeSession, classifyPress, isDrag } from "./notch/pointer";
import { applyCssVars, revealDuration, themeToCss } from "./notch/themeToCss";
import { hasParts, partsGap } from "./notch/parts";
import { RevealMachine, browserTimers, type Phase, type RevealConfig } from "./notch/reveal";
import { isSideEdge, type NotchState } from "./notch/types";
import { DissolveAnimator, browserClock, dissolveIntercept } from "./notch/dissolve";
import { DissolveFilter } from "./notch/DissolveFilter";

const STATE_CHANGED = "notch://state-changed";
// Atalho de teclado no modo escondido (spec 004b, contracts/shortcut-ipc.md).
const SHORTCUT = "notch://shortcut";
/// Espera antes de abrir o card, para não abrir de passagem (research.md R5).
export const CARD_DELAY_MS = 150;

/// Reduzir movimento do Windows (Efeitos de animação desligados), FR-014.
function prefersReducedMotion(): boolean {
  return typeof window.matchMedia === "function"
    ? window.matchMedia("(prefers-reduced-motion: reduce)").matches
    : false;
}

/// Estilo do notch a cada passo do modo escondido (research.md R4).
export function isConcealed(phase: Phase): boolean {
  return phase === "hidden" || phase === "arming" || phase === "hiding";
}

function revealConfig(state: NotchState): RevealConfig {
  return {
    revealDelayMs: state.visibility.revealDelayMs,
    hideDelayMs: state.visibility.hideDelayMs,
    effectMs: revealDuration(state, prefersReducedMotion()),
  };
}

const css = (state: NotchState) =>
  themeToCss(state, window.devicePixelRatio || 1, prefersReducedMotion());

interface Press {
  x: number;
  y: number;
}

function App() {
  const [state, setState] = useState<NotchState | null>(null);
  const press = useRef<Press | null>(null);
  const [overEdge, setOverEdge] = useState(false);
  const resize = useRef<ResizeSession | null>(null);
  const [snapshots, setSnapshots] = useState<ProviderSnapshot[]>([]);
  // Provedor do card: o do último anel sob o mouse (spec 005, FR-015).
  const [hovered, setHovered] = useState<ProviderId | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const cardRef = useRef<HTMLElement | null>(null);
  const cardTimer = useRef<number | null>(null);
  const setCardRef = useRef<(open: boolean) => Promise<void>>(() => Promise.resolve());
  // Atalho de teclado (spec 004b): sempre com o estado da renderização atual.
  const onShortcut = useRef<() => void>(() => undefined);
  // Modo escondido (spec 004): a máquina decide quando o notch aparece.
  const [phase, setPhase] = useState<Phase>("shown");
  // Mouse dentro do notch: opacidade de 100% (FR-016).
  const [pointerInside, setPointerInside] = useState(false);
  // Janela escondida pela bandeja com o mouse em cima: volta ao repouso.
  useEffect(() => {
    const onVisibility = () => {
      if (document.hidden) setPointerInside(false);
    };
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, []);
  const machine = useRef<RevealMachine | null>(null);

  useEffect(() => {
    const apply = (next: NotchState) => {
      applyCssVars(css(next));
      setState(next);
      syncMachine(next);
    };
    const syncMachine = (next: NotchState) => {
      if (next.visibility.mode !== "hover") {
        machine.current?.dispose();
        machine.current = null;
        setPhase("shown");
        return;
      }
      if (!machine.current) {
        machine.current = new RevealMachine(revealConfig(next), browserTimers, setPhase, (revealed) =>
          invoke<NotchState>("set_revealed", { revealed }).then((answer) => {
            applyCssVars(css(answer));
            setState(answer);
          }),
        );
        setPhase(machine.current.phase);
        // Região aberta de uma página anterior (recarregada): volta ao traço.
        if (next.revealed) machine.current.reset();
      } else {
        machine.current.configure(revealConfig(next));
        // O Rust voltou ao traço por fora (notch mostrado de novo pelo menu).
        if (!next.revealed && !isConcealed(machine.current.phase)) machine.current.reset();
      }
    };
    invoke<NotchState>("get_notch_state")
      .then(apply)
      // Sem estado não há como desenhar a pílula: esconde a janela para ela
      // não virar uma área invisível que segura os cliques. A bandeja segue.
      .catch(() => void getCurrentWindow().hide());
    const unlisten = listen<NotchState>(STATE_CHANGED, (event) => apply(event.payload));
    const unlistenShortcut = listen(SHORTCUT, () => onShortcut.current());
    invoke<ProviderSnapshot[]>("get_provider_snapshots")
      // Um evento pode ter chegado antes: ele vale mais que a lista inicial.
      .then((list) => {
        if (Array.isArray(list)) setSnapshots((current) => current.reduce(mergeSnapshot, list));
      })
      .catch(() => undefined);
    // Cada evento troca só o retrato do provedor que mudou (spec 005).
    const unlistenProvider = listen<ProviderSnapshot>(PROVIDER_CHANGED, (event) =>
      setSnapshots((current) => mergeSnapshot(current, event.payload)),
    );
    return () => {
      void unlisten.then((stop) => stop());
      void unlistenShortcut.then((stop) => stop());
      void unlistenProvider.then((stop) => stop());
      machine.current?.dispose();
    };
  }, []);

  const cardOpen = state?.card != null;
  const hoverMode = state?.visibility.mode === "hover";
  const concealed = hoverMode && isConcealed(phase);
  const concealedRef = useRef(false);
  concealedRef.current = concealed;

  // Card aberto segura o notch à mostra (FR-005).
  useEffect(() => {
    machine.current?.setHold(cardOpen);
  }, [cardOpen]);

  // Conteúdo novo com o card aberto (por exemplo, de erro para quatro
  // janelas): mede de novo e ajusta a janela, para o card não sair cortado.
  const cardOpenRef = useRef(false);
  cardOpenRef.current = cardOpen;
  useEffect(() => {
    if (cardOpenRef.current) void setCardRef.current(true);
  }, [snapshots, hovered]);

  // Com o card aberto, os textos relativos ("há 3 min") andam a cada 30 s.
  // Fechado, não há timer nenhum (princípio IV).
  useEffect(() => {
    if (!cardOpen) return;
    const id = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => window.clearInterval(id);
  }, [cardOpen]);

  // Dissolver (spec 009, research.md R2): o limiar anda quadro a quadro só
  // enquanto o efeito corre; parado, sem filtro (FR-006).
  const dissolveEffect = state?.visibility.effect === "dissolve";
  const effectMs = state ? revealDuration(state, prefersReducedMotion()) : 0;
  const dissolveFunc = useRef<SVGFEFuncAElement | null>(null);
  const dissolver = useRef<DissolveAnimator | null>(null);
  const [dissolving, setDissolving] = useState(false);
  const hasState = state !== null;
  // Antes da pintura: a classe nova e o filtro chegam no mesmo quadro, sem
  // um quadro do notch inteiro ou apagado antes dos grãos.
  useLayoutEffect(() => {
    if (!hasState) return;
    const target = concealed ? 0 : 1;
    const anim = dissolver.current;
    if (!anim || !dissolveEffect) {
      // Primeiro estado ou outro efeito: fica no ponto certo, sem animar.
      anim?.stop();
      dissolver.current = new DissolveAnimator(browserClock, target);
      setDissolving(false);
      return;
    }
    if (anim.progress === target && !anim.running) return;
    setDissolving(true);
    anim.to(
      target,
      effectMs,
      (p) => dissolveFunc.current?.setAttribute("intercept", String(dissolveIntercept(p))),
      () => setDissolving(false),
    );
  }, [concealed, dissolveEffect, effectMs, hasState]);
  useEffect(() => () => dissolver.current?.stop(), []);

  if (!state) {
    return null;
  }

  // Laterais (spec 014): a Pílula fica em pé; o Cartão não gira.
  const side = isSideEdge(state.visibility.edge);
  const vertical = side && state.shape !== "card";

  const shown = notchProviders(snapshots, state.providers);
  const cardProvider = hovered && shown.includes(hovered) ? hovered : shown[0];
  const cardSnapshot = cardProvider ? find(snapshots, cardProvider) : null;

  // Qual anel está sob o mouse: o card troca de provedor sem fechar.
  const onPillOver = (event: PointerEvent<HTMLDivElement>) => {
    const part = (event.target as Element).closest?.("[data-provider]");
    const id = part?.getAttribute("data-provider") as ProviderId | null | undefined;
    if (id && id !== hovered) setHovered(id);
  };

  const setScale = (scale: number, commit: boolean) =>
    void invoke("set_scale", { scale, commit });

  const cancelCardTimer = () => {
    if (cardTimer.current !== null) {
      window.clearTimeout(cardTimer.current);
      cardTimer.current = null;
    }
  };

  function setCard(open: boolean, retry = true): Promise<void> {
    const height = cardRef.current?.offsetHeight ?? 0;
    return invoke<NotchState>("set_card_open", { open, height })
      .then((next) => {
        applyCssVars(css(next));
        setState(next);
        // Perto da borda da tela o card pode ficar mais estreito e mais alto:
        // mede de novo e ajusta a janela uma vez.
        const measured = cardRef.current?.offsetHeight ?? 0;
        if (open && retry && next.card && measured > 0 && Math.abs(measured - next.card.height) > 1) {
          return setCard(true, false);
        }
      })
      .catch(() => undefined);
  }
  setCardRef.current = setCard;

  onShortcut.current = () => {
    // Arrastando ou redimensionando: ignora (FR-010).
    if (!machine.current || press.current || resize.current) return;
    cancelCardTimer();
    if (machine.current.shortcutToggle() === "hide") {
      setPointerInside(false);
      if (cardOpenRef.current) void setCard(false);
    }
  };

  // Mouse parado na pílula: abre o card depois de um instante (FR-013).
  const onPillEnter = () => {
    if (cardOpen || press.current || resize.current || concealed) return;
    cancelCardTimer();
    cardTimer.current = window.setTimeout(() => {
      cardTimer.current = null;
      // O card nunca abre com o notch escondido.
      if (press.current || resize.current || concealedRef.current) return;
      setNow(Date.now());
      void setCard(true);
    }, CARD_DELAY_MS);
  };

  // Depois de aparecer, o mouse já está sobre a pílula e não há novo
  // `pointerenter`: o primeiro movimento arma o card.
  // 100% só com o mouse sobre a pílula, não na margem transparente (FR-016).
  const markInside = (event: PointerEvent<HTMLDivElement>) => {
    if (event.pointerType !== "touch" && !pointerInside) setPointerInside(true);
  };

  const onPillMove = () => {
    if (hoverMode && !concealed && !cardOpen && cardTimer.current === null) onPillEnter();
  };

  const onFrameLeave = (event?: PointerEvent<HTMLDivElement>) => {
    // Depois de um toque o navegador manda `pointerleave`: não é saída, e o
    // card aberto por toque continua aberto (some pelo tempo do toque).
    if (hoverMode && event?.pointerType === "touch") return;
    setPointerInside(false);
    if (hoverMode) {
      if (isConcealed(phase)) machine.current?.stripLeave();
      else machine.current?.leave();
    }
    setOverEdge(false);
    cancelCardTimer();
    if (cardOpen) void setCard(false);
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (hoverMode && (event.pointerType === "touch" || event.pointerType === "pen")) {
      if (concealed) machine.current?.stripTouch();
      else machine.current?.touchActivity();
    }
    // O traço não é arrastável: para mover, chame o notch antes (caso de borda).
    if (concealed) return;
    if (event.button !== 0) return;
    // Não abre o card no meio de um aperto; se ele já estiver aberto, fecha
    // quando o arraste ou o redimensionar começar.
    cancelCardTimer();
    if (classifyPress(event.clientX, state.pill, vertical, event.clientY) === "resize") {
      // O centro da pílula, em coordenadas de tela, não muda ao redimensionar
      // (nem quando o card fecha: a janela encolhe em volta da pílula).
      const center = {
        x: event.screenX - event.clientX + state.pill.x + state.pill.width / 2,
        y: event.screenY - event.clientY + state.pill.y + state.pill.height / 2,
      };
      resize.current = new ResizeSession(
        center,
        { x: event.screenX, y: event.screenY },
        vertical ? state.pill.height / 2 : state.pill.width / 2,
        state.scale,
        setScale,
        undefined,
        undefined,
        vertical ? "y" : "x",
      );
      event.currentTarget.setPointerCapture(event.pointerId);
    } else {
      press.current = { x: event.screenX, y: event.screenY };
    }
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (concealed) {
      // Sobre o traço: cada movimento recomeça a espera (research.md R4).
      if (event.pointerType !== "touch" && phase !== "hiding") machine.current?.stripMove();
      else if (phase === "hiding") machine.current?.enter();
      return;
    }
    if (hoverMode && event.pointerType !== "touch") machine.current?.enter();
    // Na área transparente da janela ampliada (fora da pílula e do card):
    // fecha o card e devolve os cliques ao app de baixo.
    if (cardOpen && event.target === event.currentTarget && !press.current && !resize.current) {
      // A janela encolhe debaixo do cursor e o `pointerleave` pode não vir.
      setPointerInside(false);
      void setCard(false);
      return;
    }
    if (!resize.current && !press.current) {
      // Cursor de redimensionar só nas pontas (FR-023).
      setOverEdge(classifyPress(event.clientX, state.pill, vertical, event.clientY) === "resize");
    }
    if (resize.current) {
      resize.current.move({ x: event.screenX, y: event.screenY });
    } else if (press.current) {
      const dx = event.screenX - press.current.x;
      const dy = event.screenY - press.current.y;
      if (isDrag(dx, dy)) {
        press.current = null;
        // Com o card aberto, volta ao tamanho da pílula antes de arrastar,
        // para a posição salva ser a da pílula.
        const ready = cardOpen ? setCard(false) : Promise.resolve();
        void ready.then(() => getCurrentWindow().startDragging());
      }
    }
  };

  // Soltar, cancelar ou perder a captura (janela escondida, troca de foco)
  // termina o redimensionar com commit, para a escala não ficar provisória.
  const finish = (event: PointerEvent<HTMLDivElement>) => {
    press.current = null;
    if (resize.current) {
      resize.current.end();
      resize.current = null;
      if (event.currentTarget.hasPointerCapture(event.pointerId)) {
        event.currentTarget.releasePointerCapture(event.pointerId);
      }
    }
  };

  const frameClass = [
    "notch-frame",
    overEdge && !concealed ? "notch-frame--edge" : "",
    concealed ? "notch-frame--concealed" : "",
    state.visibility.edge === "bottom" ? "notch-frame--bottom" : "",
    side ? `notch-frame--side notch-frame--${state.visibility.edge}` : "",
    vertical ? "notch-frame--vertical" : "",
    `notch-frame--shape-${state.shape}`,
    state.weekRing === "dotted" ? "notch-frame--week-dotted" : "",
    state.visibility.effect === "slide" ? "notch-frame--slide" : "",
    state.visibility.effect === "zoom" ? "notch-frame--zoom" : "",
    state.visibility.effect === "blur" ? "notch-frame--blur" : "",
    dissolveEffect ? "notch-frame--dissolve" : "",
    (pointerInside || cardOpen) && !concealed ? "notch-frame--active" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div
      className={frameClass}
      data-phase={hoverMode ? phase : undefined}
      data-dissolving={dissolving ? "" : undefined}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={finish}
      onPointerCancel={finish}
      onLostPointerCapture={finish}
      onPointerLeave={onFrameLeave}
    >
      {hoverMode && (phase === "hidden" || phase === "arming") && (
        <div className="notch-strip" aria-hidden="true" />
      )}
      {dissolveEffect && <DissolveFilter funcRef={dissolveFunc} />}
      <div
        className="notch-hover"
        onPointerEnter={(event) => {
          markInside(event);
          onPillEnter();
        }}
        onPointerOver={onPillOver}
        onPointerMove={(event) => {
          markInside(event);
          onPillMove();
        }}
      >
        <Notch
          shape={state.shape}
          drop={
            state.shape === "drop"
              ? {
                  width: state.pill.width,
                  height: state.pill.height,
                  shoulder: state.theme.shapes.drop.shoulderRadius * state.scale,
                  edge: state.visibility.edge,
                }
              : undefined
          }
          parts={
            hasParts(state.shape)
              ? {
                  width: vertical ? state.pill.height : state.pill.width,
                  gap: partsGap(state.theme, state.scale, state.shape),
                  scale: state.scale,
                  vertical,
                }
              : undefined
          }
          now={now}
          snapshots={snapshots}
          order={state.providers}
          warningAt={state.theme.usage.warningAt}
          criticalAt={state.theme.usage.criticalAt}
        />
      </div>
      {cardSnapshot && (
        <UsageCard
          ref={cardRef}
          snapshot={cardSnapshot}
          now={now}
          warningAt={state.theme.usage.warningAt}
          criticalAt={state.theme.usage.criticalAt}
          hidden={!cardOpen}
        />
      )}
    </div>
  );
}

export default App;
