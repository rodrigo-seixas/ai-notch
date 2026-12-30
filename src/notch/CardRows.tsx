// Linhas do Cartão (spec 006, história 2; research.md R4): uma por IA, com o
// anel (que já escreve o percentual), o nome e a hora do reinício da janela
// que o anel mostra. Sem anel, o texto de estado da pílula, nunca 0%.
import { ProviderPart } from "./Notch";
import { PROVIDER_NAMES, find } from "./provider";
import type { ProviderId, ProviderSnapshot } from "./provider";
import { shortResetText } from "./usageText";

interface CardRowsProps {
  snapshots: ProviderSnapshot[];
  /** IAs do notch, na ordem (spec 016). */
  ids: ProviderId[];
  warningAt: number;
  criticalAt: number;
  now: number;
}

/// Reinício da janela que o anel mostra, achada pelo rótulo.
function ringReset(s: ProviderSnapshot, now: number): string {
  if (!s.ring) return "";
  const w = s.windows.find((x) => x.label === s.ring!.label);
  return w ? shortResetText(w.resetsAt, now, w.expired) : "";
}

export function CardRows({ snapshots, ids, warningAt, criticalAt, now }: CardRowsProps) {
  if (ids.length === 0) {
    return (
      <span className="notch__row">
        <span className="notch__row-name">AI Notch</span>
      </span>
    );
  }
  return (
    <>
      {ids.map((id) => {
        const s = find(snapshots, id)!;
        const reset = ringReset(s, now);
        return (
          <span key={id} className="notch__row notch__provider" data-provider={id}>
            <ProviderPart snapshot={s} warningAt={warningAt} criticalAt={criticalAt} both={false} />
            <span className="notch__row-name">{PROVIDER_NAMES[id]}</span>
            {reset && <span className="notch__row-reset">{reset}</span>}
          </span>
        );
      })}
    </>
  );
}
