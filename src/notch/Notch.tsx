// A pílula do notch. Toda a aparência vem das variáveis CSS do tema.
import icon from "../../src-tauri/icons/32x32.png";
import { PROVIDER_NAMES, find } from "./provider";
import type { ProviderId, ProviderSnapshot } from "./provider";
import { CardRows } from "./CardRows";
import { Ring } from "./Ring";
import type { Shape } from "./types";
import { codexInNotch, notchText } from "./usageText";
import "./notch.css";

interface NotchProps {
  snapshots?: ProviderSnapshot[];
  warningAt?: number;
  criticalAt?: number;
  /** Forma efetiva (spec 006); o Cartão mostra uma linha por IA. */
  shape?: Shape;
  /** "Agora" injetado, para o reinício das linhas do Cartão. */
  now?: number;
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
  /** Os dois provedores aparecem: anel com símbolo e nome do provedor. */
  both: boolean;
}

/// Anel (ou texto curto) de um provedor.
export function ProviderPart({ snapshot, warningAt, criticalAt, both }: ProviderPartProps) {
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
          label={both ? `${name}, ${snapshot.ring.label}` : snapshot.ring.label}
          expired={snapshot.ring.expired}
          provider={both ? snapshot.provider : undefined}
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
// (spec 005, FR-014). Só com os dois os anéis ganham símbolo e nome; sem o
// Codex, o notch fica igual ao da v0.3.1. Sem nada para mostrar, o nome do app.
/// Provedores que aparecem no notch, na ordem (cada um abre o próprio card).
export function notchProviders(snapshots: ProviderSnapshot[]): ProviderId[] {
  const out: ProviderId[] = [];
  if (find(snapshots, "claude")) out.push("claude");
  if (codexInNotch(find(snapshots, "codex"))) out.push("codex");
  return out;
}

export function Notch({
  snapshots = [],
  warningAt = 70,
  criticalAt = 90,
  shape = "pill",
  now = Date.now(),
}: NotchProps) {
  if (shape === "card") {
    return (
      <main className="notch notch--card">
        <CardRows snapshots={snapshots} warningAt={warningAt} criticalAt={criticalAt} now={now} />
      </main>
    );
  }
  const claude = find(snapshots, "claude");
  const codex = find(snapshots, "codex");
  const showCodex = codexInNotch(codex);
  const both = claude !== null && showCodex;
  return (
    <main className="notch">
      <img className="notch__icon" src={icon} alt="" aria-hidden="true" draggable={false} />
      {!claude && !showCodex && <span>AI Notch</span>}
      {claude && (
        <span className="notch__provider" data-provider="claude">
          <ProviderPart snapshot={claude} warningAt={warningAt} criticalAt={criticalAt} both={both} />
        </span>
      )}
      {codex && showCodex && (
        <span className="notch__provider" data-provider="codex">
          <ProviderPart snapshot={codex} warningAt={warningAt} criticalAt={criticalAt} both={both} />
        </span>
      )}
    </main>
  );
}
