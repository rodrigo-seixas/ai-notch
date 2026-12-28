// A pílula do notch. Toda a aparência vem das variáveis CSS do tema.
import icon from "../../src-tauri/icons/32x32.png";
import { PROVIDER_NAMES, find } from "./provider";
import type { ProviderSnapshot } from "./provider";
import { Ring } from "./Ring";
import { codexInNotch, notchText } from "./usageText";
import "./notch.css";

interface NotchProps {
  snapshots?: ProviderSnapshot[];
  warningAt?: number;
  criticalAt?: number;
}

// Login vencido também esmaece: é a última leitura, não a atual (v0.3.1).
const isDimmed = (s: ProviderSnapshot) =>
  s.status === "stale" || s.status === "backoff" || s.status === "needsAuth";

const ALERT_LABEL = {
  claude: "Login do Claude expirado",
  codex: "Login do Codex necessário",
};

interface ProviderPartProps {
  snapshot: ProviderSnapshot;
  warningAt: number;
  criticalAt: number;
}

/// Anel (ou texto curto) de um provedor.
function ProviderPart({ snapshot, warningAt, criticalAt }: ProviderPartProps) {
  const name = PROVIDER_NAMES[snapshot.provider];
  const alert = snapshot.status === "needsAuth" && (
    <span
      className="notch__alert"
      role="img"
      aria-label={ALERT_LABEL[snapshot.provider]}
      // Sem anel, o Claude já diz "Login" em texto; o Codex só tem o nome.
      aria-hidden={snapshot.ring || snapshot.provider === "codex" ? undefined : true}
    >
      !
    </span>
  );
  if (snapshot.ring) {
    return (
      <>
        {alert}
        <Ring
          percent={snapshot.ring.percent}
          warningAt={warningAt}
          criticalAt={criticalAt}
          dimmed={isDimmed(snapshot)}
          label={`${name}, ${snapshot.ring.label}`}
          expired={snapshot.ring.expired}
          provider={snapshot.provider}
        />
      </>
    );
  }
  return (
    <span className={`notch__status notch__status--${snapshot.status}`}>
      {alert}
      {notchText(snapshot)}
    </span>
  );
}

// Arrastar e redimensionar ficam no App, que conhece a margem (pointer.ts).
// O Claude segue a spec 003; o Codex só aparece quando tem algo a mostrar
// (spec 005, FR-014). Sem nada para mostrar, o nome do app.
export function Notch({ snapshots = [], warningAt = 70, criticalAt = 90 }: NotchProps) {
  const claude = find(snapshots, "claude");
  const codex = find(snapshots, "codex");
  const showCodex = codexInNotch(codex);
  return (
    <main className="notch">
      <img className="notch__icon" src={icon} alt="" aria-hidden="true" draggable={false} />
      {!claude && !showCodex && <span>AI Notch</span>}
      {claude && <ProviderPart snapshot={claude} warningAt={warningAt} criticalAt={criticalAt} />}
      {codex && showCodex && (
        <ProviderPart snapshot={codex} warningAt={warningAt} criticalAt={criticalAt} />
      )}
    </main>
  );
}
