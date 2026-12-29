// Anel de consumo: o percentual desenhado e sempre escrito ao lado, porque a
// cor não pode ser o único sinal (constituição, princípio V; spec 003, FR-011).
import type { ProviderId } from "./provider";
import { ProviderLogo } from "./ProviderLogo";
import { band, drawPercent, percentText } from "./usageText";

interface RingProps {
  percent: number;
  warningAt: number;
  criticalAt: number;
  dimmed: boolean;
  label: string;
  /** A janela reiniciou depois da leitura: mostra "—" e o anel vazio. */
  expired?: boolean;
  /** Ícone oficial do provedor no centro (spec 005; oficial na spec 010). */
  provider?: ProviderId;
  /** Percentual dentro do anel, no lugar do ícone (Furo na tela, spec 010). */
  inside?: boolean;
  /** Anel de fora, mais fino: a semana em volta da sessão (spec 013). O
   * traço (contínuo ou pontilhado) vem da classe do quadro do notch. */
  outer?: { label: string; percent: number; expired: boolean } | null;
}

// Geometria em unidades do viewBox (não são px de tela).
/** Texto dentro do anel (Furo): menor quando tem 4 caracteres ("100%"). */
const percentFont = (text: string) => (text.length >= 4 ? 9 : 10.5);
const R = 15.9155; // circunferência = 100
/** Anel da semana (spec 013, ajustado na 0.13.1): por fora do anel da sessão,
 * que não muda. O desenho ganha margem e cresce; o ícone fica do mesmo tamanho. */
export const R_OUTER = 21;
/** Margem do desenho com o anel da semana, em unidades do viewBox. */
export const OUTER_PAD = 5;
/** Ícone do provedor: metade da caixa do anel (13 px no tema padrão em 100%). */
export const LOGO = 18;

/// Arco do consumo, do topo no sentido horário, como caminho e não como
/// traço tracejado: com `vector-effect: non-scaling-stroke`, o tracejado é
/// medido em px de tela e o anel mostrava um percentual errado fora de 36 px
/// (v0.11.1, bug do anel do Claude).
export function arcPath(fraction: number, r: number = R): string {
  const f = Math.min(1, Math.max(0, fraction));
  const at = (t: number) => {
    const a = 2 * Math.PI * t - Math.PI / 2;
    return `${(18 + r * Math.cos(a)).toFixed(3)} ${(18 + r * Math.sin(a)).toFixed(3)}`;
  };
  // Volta inteira: dois meios arcos (um arco só, do ponto a ele mesmo, some).
  if (f >= 1) return `M ${at(0)} A ${r} ${r} 0 1 1 ${at(0.5)} A ${r} ${r} 0 1 1 ${at(0)}`;
  return `M ${at(0)} A ${r} ${r} 0 ${f > 0.5 ? 1 : 0} 1 ${at(f)}`;
}

/** Texto falado de um anel. */
function spokenText(label: string, percent: number, expired: boolean, dimmed: boolean): string {
  return expired
    ? `${label}: sem dado atual, a janela reiniciou`
    : `${label}: ${percentText(percent)} usado${dimmed ? " (dado antigo)" : ""}`;
}

export function Ring({
  percent,
  warningAt,
  criticalAt,
  dimmed,
  label,
  expired = false,
  provider,
  inside = false,
  outer = null,
}: RingProps) {
  // Janela vencida não tem faixa: a cor não pode sinalizar um dado que já não vale.
  const level = expired ? "expired" : band(percent, warningAt, criticalAt);
  const filled = expired ? 0 : drawPercent(percent) / 100;
  const text = expired ? "—" : percentText(percent);
  const outerFilled = outer && !outer.expired ? drawPercent(outer.percent) / 100 : 0;
  const outerLevel = outer ? (outer.expired ? "expired" : band(outer.percent, warningAt, criticalAt)) : null;
  const spoken =
    spokenText(label, percent, expired, dimmed) +
    (outer ? `; ${spokenText(outer.label, outer.percent, outer.expired, dimmed)}` : "");
  return (
    <span
      className={`ring ring--${level}${dimmed ? " ring--dimmed" : ""}${inside ? " ring--inside" : ""}${outer ? " ring--outer" : ""}`}
      role="img"
      aria-label={spoken}
    >
      <svg
        className="ring__svg"
        viewBox={outer ? `${-OUTER_PAD} ${-OUTER_PAD} ${36 + 2 * OUTER_PAD} ${36 + 2 * OUTER_PAD}` : "0 0 36 36"}
        aria-hidden="true"
      >
        {outer && (
          <g className={`ring__outer ring__outer--${outerLevel}`} data-ring="week">
            {/* Trilho como caminho, do topo: no pontilhado, os pontos do arco
                caem em cima dos do trilho. */}
            <path className="ring__outer-track" d={arcPath(1, R_OUTER)} />
            {outerFilled > 0 && <path className="ring__outer-value" d={arcPath(outerFilled, R_OUTER)} />}
          </g>
        )}
        <circle className="ring__track" cx="18" cy="18" r={R} />
        {filled > 0 && <path className="ring__value" d={arcPath(filled)} />}
        {provider && !inside && <ProviderLogo provider={provider} x={18 - LOGO / 2} y={18 - LOGO / 2} size={LOGO} />}
        {inside && (
          <text
            className="ring__inside"
            x="18"
            y="18"
            fontSize={percentFont(text)}
            textAnchor="middle"
            dominantBaseline="central"
          >
            {text}
          </text>
        )}
      </svg>
      {!inside && (
        <span className="ring__text" aria-hidden="true">
          {text}
        </span>
      )}
    </span>
  );
}
