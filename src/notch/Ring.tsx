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
        <circle
          className="ring__value"
          cx="18"
          cy="18"
          r={R}
          strokeDasharray={`${filled} ${C - filled}`}
          strokeDashoffset={C / 4}
        />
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
