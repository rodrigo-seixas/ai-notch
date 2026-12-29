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
}

// Geometria em unidades do viewBox (não são px de tela).
/** Texto dentro do anel (Furo): menor quando tem 4 caracteres ("100%"). */
const percentFont = (text: string) => (text.length >= 4 ? 9 : 10.5);
const R = 15.9155; // circunferência = 100
const C = 2 * Math.PI * R;

/// Arco do consumo, do topo no sentido horário, como caminho e não como
/// traço tracejado: com `vector-effect: non-scaling-stroke`, o tracejado é
/// medido em px de tela e o anel mostrava um percentual errado fora de 36 px
/// (v0.11.1, bug do anel do Claude).
export function arcPath(fraction: number): string {
  const f = Math.min(1, Math.max(0, fraction));
  const at = (t: number) => {
    const a = 2 * Math.PI * t - Math.PI / 2;
    return `${(18 + R * Math.cos(a)).toFixed(3)} ${(18 + R * Math.sin(a)).toFixed(3)}`;
  };
  // Volta inteira: dois meios arcos (um arco só, do ponto a ele mesmo, some).
  if (f >= 1) return `M ${at(0)} A ${R} ${R} 0 1 1 ${at(0.5)} A ${R} ${R} 0 1 1 ${at(0)}`;
  return `M ${at(0)} A ${R} ${R} 0 ${f > 0.5 ? 1 : 0} 1 ${at(f)}`;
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
}: RingProps) {
  // Janela vencida não tem faixa: a cor não pode sinalizar um dado que já não vale.
  const level = expired ? "expired" : band(percent, warningAt, criticalAt);
  const filled = expired ? 0 : (drawPercent(percent) / 100) * C;
  const text = expired ? "—" : percentText(percent);
  const spoken = expired
    ? `${label}: sem dado atual, a janela reiniciou`
    : `${label}: ${text} usado${dimmed ? " (dado antigo)" : ""}`;
  return (
    <span
      className={`ring ring--${level}${dimmed ? " ring--dimmed" : ""}${inside ? " ring--inside" : ""}`}
      role="img"
      aria-label={spoken}
    >
      <svg className="ring__svg" viewBox="0 0 36 36" aria-hidden="true">
        <circle className="ring__track" cx="18" cy="18" r={R} />
        {filled > 0 && <path className="ring__value" d={arcPath(filled / C)} />}
        {provider && !inside && <ProviderLogo provider={provider} x={10} y={10} size={16} />}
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
