// Anel de consumo: o percentual desenhado e sempre escrito ao lado, porque a
// cor não pode ser o único sinal (constituição, princípio V; spec 003, FR-011).
import { band, drawPercent, percentText } from "./usageText";

interface RingProps {
  percent: number;
  warningAt: number;
  criticalAt: number;
  dimmed: boolean;
  label: string;
}

// Geometria em unidades do viewBox (não são px de tela).
const R = 15.9155; // circunferência = 100
const C = 2 * Math.PI * R;

export function Ring({ percent, warningAt, criticalAt, dimmed, label }: RingProps) {
  const level = band(percent, warningAt, criticalAt);
  const filled = (drawPercent(percent) / 100) * C;
  const text = percentText(percent);
  return (
    <span
      className={`ring ring--${level}${dimmed ? " ring--dimmed" : ""}`}
      role="img"
      aria-label={`${label}: ${text} usado${dimmed ? " (dado antigo)" : ""}`}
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
      </svg>
      <span className="ring__text" aria-hidden="true">
        {text}
      </span>
    </span>
  );
}
