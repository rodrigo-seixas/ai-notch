import type { Ref } from "react";
import { dissolveIntercept, DISSOLVE_SLOPE } from "./dissolve";

export const DISSOLVE_FILTER_ID = "notch-dissolve";

/**
 * Filtro do efeito Dissolver (spec 009, research.md R1): ruído fixo vira
 * máscara de grãos e o limiar (o `intercept` do feFuncA, mexido pelo App
 * quadro a quadro) decide quantos grãos passam. Só é usado durante o efeito.
 */
export function DissolveFilter({ funcRef }: { funcRef: Ref<SVGFEFuncAElement> }) {
  return (
    <svg className="notch-dissolve" width="0" height="0" aria-hidden="true" focusable="false">
      <filter
        id={DISSOLVE_FILTER_ID}
        // Margem larga para a sombra do tema (até 36 px com a escala) não
        // ficar cortada durante o efeito (FR-008).
        x="-25%"
        y="-150%"
        width="150%"
        height="400%"
        colorInterpolationFilters="sRGB"
      >
        <feTurbulence type="fractalNoise" baseFrequency="0.55" numOctaves={2} seed={7} result="noise" />
        <feColorMatrix
          in="noise"
          type="matrix"
          values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  1 0 0 0 0"
          result="grains"
        />
        <feComponentTransfer in="grains" result="mask">
          <feFuncA ref={funcRef} type="linear" slope={DISSOLVE_SLOPE} intercept={dissolveIntercept(1)} />
        </feComponentTransfer>
        <feComposite in="SourceGraphic" in2="mask" operator="in" />
      </filter>
    </svg>
  );
}
