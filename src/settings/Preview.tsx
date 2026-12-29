// Pré-visualização ao vivo da Aparência (spec 015, FR-004): o notch de
// verdade, com os dados das IAs e as escolhas de agora, sempre no topo.
import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { Play } from "lucide-react";
import { Notch } from "../notch/Notch";
import { DissolveFilter } from "../notch/DissolveFilter";
import { DissolveAnimator, browserClock, dissolveIntercept } from "../notch/dissolve";
import { hasParts, partsGap } from "../notch/parts";
import { revealDuration, themeToCss } from "../notch/themeToCss";
import type { ProviderSnapshot } from "../notch/provider";
import type { NotchState } from "../notch/types";

/** Tempo escondido no meio do "Testar animação", em ms. */
export const PREVIEW_PAUSE_MS = 500;

const reducedMotion = () =>
  typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

interface PreviewProps {
  state: NotchState;
  snapshots: ProviderSnapshot[];
  caption: string;
  now?: number;
}

export function Preview({ state, snapshots, caption, now }: PreviewProps) {
  const [concealed, setConcealed] = useState(false);
  const [testing, setTesting] = useState(false);
  const timers = useRef<number[]>([]);
  useEffect(() => () => timers.current.forEach((t) => window.clearTimeout(t)), []);
  const effectMs = revealDuration(state, reducedMotion());

  // Some, espera e volta com o efeito escolhido.
  const test = () => {
    if (testing) return;
    setTesting(true);
    setConcealed(true);
    timers.current.push(
      window.setTimeout(() => setConcealed(false), effectMs + PREVIEW_PAUSE_MS),
      window.setTimeout(() => setTesting(false), 2 * effectMs + PREVIEW_PAUSE_MS),
    );
  };

  // Dissolver: o mesmo filtro do notch, quadro a quadro só durante o efeito.
  const dissolve = state.visibility.effect === "dissolve";
  const funcRef = useRef<SVGFEFuncAElement | null>(null);
  const animator = useRef<DissolveAnimator | null>(null);
  const [dissolving, setDissolving] = useState(false);
  useLayoutEffect(() => {
    const target = concealed ? 0 : 1;
    if (!animator.current || !dissolve) {
      animator.current?.stop();
      animator.current = new DissolveAnimator(browserClock, target);
      setDissolving(false);
      return;
    }
    if (animator.current.progress === target && !animator.current.running) return;
    setDissolving(true);
    animator.current.to(
      target,
      effectMs,
      (p) => funcRef.current?.setAttribute("intercept", String(dissolveIntercept(p))),
      () => setDissolving(false),
    );
  }, [concealed, dissolve, effectMs]);
  useEffect(() => () => animator.current?.stop(), []);

  const vars = {
    ...themeToCss(state, window.devicePixelRatio || 1, reducedMotion()),
    // O notch fica no canto do palco, que está centralizado no quadro.
    "--notch-x": "0px",
    "--notch-y": "0px",
    "--notch-margin": "0px",
  } as CSSProperties;
  const effect = state.visibility.effect;
  const frameClass = [
    "notch-frame",
    "preview__frame",
    `notch-frame--shape-${state.shape}`,
    state.weekRing === "dotted" ? "notch-frame--week-dotted" : "",
    effect === "slide" || effect === "zoom" || effect === "blur" ? `notch-frame--${effect}` : "",
    dissolve ? "notch-frame--dissolve" : "",
    concealed ? "notch-frame--concealed" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <section className="card preview" aria-labelledby="preview-title">
      <div className="preview__head">
        <h3 id="preview-title" className="preview__title">
          Pré-visualização ao vivo
        </h3>
        <button type="button" className="ghost" onClick={test} aria-disabled={testing}>
          <Play aria-hidden="true" className="preview__play" />
          Testar animação
        </button>
      </div>
      <div className="preview__screen">
        <div className={frameClass} data-dissolving={dissolving ? "" : undefined} aria-hidden={concealed || undefined}>
          {dissolve && <DissolveFilter funcRef={funcRef} />}
          <div className="preview__stage" style={{ ...vars, width: state.pill.width, height: state.pill.height }}>
            <Notch
              shape={state.shape}
              drop={
                state.shape === "drop"
                  ? {
                      width: state.pill.width,
                      height: state.pill.height,
                      shoulder: state.theme.shapes.drop.shoulderRadius * state.scale,
                      edge: "top",
                    }
                  : undefined
              }
              parts={
                hasParts(state.shape)
                  ? { width: state.pill.width, gap: partsGap(state.theme, state.scale, state.shape), scale: state.scale }
                  : undefined
              }
              now={now}
              snapshots={snapshots}
              warningAt={state.theme.usage.warningAt}
              criticalAt={state.theme.usage.criticalAt}
            />
          </div>
        </div>
        <p className="preview__caption">{caption}</p>
      </div>
    </section>
  );
}
