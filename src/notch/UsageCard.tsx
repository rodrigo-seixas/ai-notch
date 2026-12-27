// Card de detalhes (spec 003, história 2). Só variáveis do tema; nunca mostra
// token, e-mail ou identificador de conta (FR-016): o retrato não os tem.
import { forwardRef } from "react";
import type { ProviderSnapshot } from "./provider";
import { band, cardWindows, drawPercent, footerText, percentText, resetText } from "./usageText";

interface UsageCardProps {
  snapshot: ProviderSnapshot;
  now: number;
  warningAt: number;
  criticalAt: number;
  hidden: boolean;
}

export const UsageCard = forwardRef<HTMLElement, UsageCardProps>(function UsageCard(
  { snapshot, now, warningAt, criticalAt, hidden },
  ref,
) {
  const windows = cardWindows(snapshot);
  // Dado antigo: as barras esmaecem; os textos mantêm o contraste.
  const dimmed =
    snapshot.status === "stale" || snapshot.status === "backoff" || snapshot.status === "needsAuth";
  return (
    <section
      ref={ref}
      className={`usage-card${hidden ? " usage-card--measuring" : ""}`}
      aria-label="Consumo do Claude"
      aria-hidden={hidden}
    >
      <h2 className="usage-card__title">Claude</h2>
      {windows.length > 0 && (
        <ul className={`usage-card__list${dimmed ? " usage-card__list--dimmed" : ""}`}>
          {windows.map((w) => (
            <li key={w.id} className="usage-card__row">
              <div className="usage-card__head">
                <span>{w.label}</span>
                <span className="usage-card__percent">
                  {w.expired ? "—" : percentText(w.percent)}
                </span>
              </div>
              <div
                className={`usage-card__bar usage-card__bar--${w.expired ? "expired" : band(w.percent, warningAt, criticalAt)}`}
                role="progressbar"
                aria-label={w.label}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={w.expired ? undefined : drawPercent(w.percent)}
                aria-valuetext={w.expired ? "sem dado atual" : undefined}
              >
                <span style={{ width: `${w.expired ? 0 : drawPercent(w.percent)}%` }} />
              </div>
              <div className="usage-card__reset">{resetText(w.resetsAt, now, w.expired)}</div>
            </li>
          ))}
        </ul>
      )}
      <footer className="usage-card__footer">
        <span>{footerText(snapshot, now)}</span>
        {snapshot.plan && snapshot.status !== "none" && (
          <span className="usage-card__plan">{snapshot.plan}</span>
        )}
      </footer>
    </section>
  );
});
