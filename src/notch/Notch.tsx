// A pílula do notch. Toda a aparência vem das variáveis CSS do tema.
import icon from "../../src-tauri/icons/32x32.png";
import type { ProviderSnapshot } from "./provider";
import { Ring } from "./Ring";
import { notchText } from "./usageText";
import "./notch.css";

interface NotchProps {
  snapshot?: ProviderSnapshot | null;
  warningAt?: number;
  criticalAt?: number;
}

// Arrastar e redimensionar ficam no App, que conhece a margem (pointer.ts).
// Sem retrato (antes da primeira leitura chegar), mostra o nome do app.
export function Notch({ snapshot = null, warningAt = 70, criticalAt = 90 }: NotchProps) {
  // Login vencido também esmaece: é a última leitura, não a atual (v0.3.1).
  const dimmed =
    snapshot?.status === "stale" ||
    snapshot?.status === "backoff" ||
    snapshot?.status === "needsAuth";
  return (
    <main className="notch">
      <img className="notch__icon" src={icon} alt="" aria-hidden="true" draggable={false} />
      {!snapshot && <span>AI Notch</span>}
      {snapshot?.ring && snapshot.status === "needsAuth" && (
        <span className="notch__alert" role="img" aria-label="Login do Claude expirado">
          !
        </span>
      )}
      {snapshot?.ring && (
        <Ring
          percent={snapshot.ring.percent}
          warningAt={warningAt}
          criticalAt={criticalAt}
          dimmed={dimmed}
          label={snapshot.ring.label}
          expired={snapshot.ring.expired}
        />
      )}
      {snapshot && !snapshot.ring && (
        <span className={`notch__status notch__status--${snapshot.status}`}>
          {snapshot.status === "needsAuth" && (
            <span className="notch__alert" aria-hidden="true">
              !
            </span>
          )}
          {notchText(snapshot)}
        </span>
      )}
    </main>
  );
}
