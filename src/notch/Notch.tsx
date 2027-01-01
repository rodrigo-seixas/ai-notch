// O notch nas seis formas. Toda a aparência vem das variáveis CSS do tema.
import type { CSSProperties } from "react";
import icon from "../../src-tauri/icons/32x32.png";
import { PROVIDER_NAMES, find } from "./provider";
import type { ProviderId, ProviderSnapshot } from "./provider";
import { CardRows } from "./CardRows";
import { DropShape } from "./DropShape";
import { hasParts, partXs, shownProviders } from "./parts";
import type { PartsShape } from "./parts";
import { ProviderLogo } from "./ProviderLogo";
import { Ring } from "./Ring";
import type { Edge, Shape } from "./types";
import { cliInNotch } from "./usageText";
import "./notch.css";

interface NotchProps {
  snapshots?: ProviderSnapshot[];
  warningAt?: number;
  criticalAt?: number;
  /** Forma efetiva (spec 006); o Cartão mostra uma linha por IA. */
  shape?: Shape;
  /** "Agora" injetado, para o reinício das linhas do Cartão. */
  now?: number;
  /** Medidas da Gota, em px lógicos já na escala. */
  drop?: { width: number; height: number; shoulder: number; edge: Edge };
  /** Formas com partes (spec 010): largura da forma e espaço entre as partes.
   *  Em pé na lateral (spec 016), `width` é a altura e as partes empilham. */
  parts?: { width: number; gap: number; scale: number; vertical?: boolean };
  /** IAs ligadas, na ordem escolhida (spec 016). Sem ela, a ordem padrão. */
  order?: ProviderId[];
}

/// O que a Gota mostra: a mesma regra das outras formas (spec 010, FR-007).
export const dropContent = shownProviders;

// Login vencido também esmaece: é a última leitura, não a atual (v0.3.1).
const isDimmed = (s: ProviderSnapshot) =>
  s.status === "stale" || s.status === "backoff" || s.status === "needsAuth";

const alertLabel = (id: ProviderId) =>
  id === "claude" ? "Login do Claude expirado" : `Login do ${PROVIDER_NAMES[id]} necessário`;

interface ProviderPartProps {
  snapshot: ProviderSnapshot;
  warningAt: number;
  criticalAt: number;
  /** Mais de uma IA no notch: o nome do provedor entra no rótulo do anel. */
  both: boolean;
  /** Percentual dentro do anel (Furo na tela). */
  inside?: boolean;
}

/// IA sem login (spec 011, FR-008): no notch, só o "!" vermelho.
export const isDisconnected = (s: ProviderSnapshot) => s.status === "none" && s.noneReason === "notConnected";

/// "!" vermelho da IA sem login, com o nome para o leitor de tela.
function Disconnected({ provider }: { provider: ProviderId }) {
  return (
    <span className="notch__alert notch__alert--disconnected" role="img" aria-label={`${PROVIDER_NAMES[provider]}: não conectado`}>
      !
    </span>
  );
}

/// Rótulo do "!" sem leitura: o que houve, com o nome da IA.
function statusLabel(s: ProviderSnapshot): string {
  const name = PROVIDER_NAMES[s.provider];
  switch (s.status) {
    case "needsAuth":
      return alertLabel(s.provider);
    case "error":
      return `${name}: Sem dados`;
    case "backoff":
      return `${name}: Aguardando`;
    case "stale":
      return `${name}: Dado antigo`;
    case "none":
      if (s.noneReason === "nothingMeasured") return `${name}: Sem medição`;
      if (s.noneReason === null) return `${name}: Lendo o consumo`;
      return `${name}: não conectado`;
    default:
      return `${name}: Sem dados`;
  }
}

/// Anel (ou texto curto) de um provedor, com o ícone oficial (spec 010).
export function ProviderPart({ snapshot, warningAt, criticalAt, both, inside = false }: ProviderPartProps) {
  const name = PROVIDER_NAMES[snapshot.provider];
  if (isDisconnected(snapshot)) return <Disconnected provider={snapshot.provider} />;
  const alert = snapshot.status === "needsAuth" && (
    <span className="notch__alert" role="img" aria-label={alertLabel(snapshot.provider)}>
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
          // Sozinho, só o Claude dispensa o nome (spec 003); as outras IAs
          // sempre dizem qual são (spec 012).
          label={both || snapshot.provider !== "claude" ? `${name}, ${snapshot.ring.label}` : snapshot.ring.label}
          expired={snapshot.ring.expired}
          provider={snapshot.provider}
          inside={inside}
          outer={snapshot.outerRing ?? null}
        />
      </>
    );
  }
  return <NoReading snapshot={snapshot} />;
}

/// Sem leitura, em todas as formas (spec 017): só o ícone da IA e um sinal.
/// "!" vermelho quando o consumo não pôde ser lido (login, erro); "—" neutro
/// quando ainda está lendo, esperando ou a IA não mediu nada (princípio III:
/// alarme só quando há algo errado). O que houve fica no rótulo e no card
/// ao passar o mouse.
export function NoReading({ snapshot }: { snapshot: ProviderSnapshot }) {
  const failed = snapshot.status === "needsAuth" || snapshot.status === "error";
  return (
    <span
      className={`notch__status notch__part-status notch__status--${snapshot.status}`}
      role="img"
      aria-label={statusLabel(snapshot)}
    >
      <ProviderLogo provider={snapshot.provider} className="notch__part-logo" />
      {failed ? (
        <span className="notch__alert" aria-hidden="true">
          !
        </span>
      ) : (
        <span className="notch__pending" aria-hidden="true">
          —
        </span>
      )}
    </span>
  );
}

// Arrastar e redimensionar ficam no App, que conhece a margem (pointer.ts).
// O Claude segue a spec 003; Codex e Grok só aparecem quando têm algo a
// mostrar (spec 005, FR-014; spec 012). O Copilot (ainda não lido pelo Rust)
// segue a regra do Claude. Sem nada para mostrar, o nome do app.
/// Ordem padrão do notch, sem escolha do usuário.
/// O Copilot ainda não é lido pelo Rust: fica fora, como em `NOTCH_PROVIDERS`.
export const DEFAULT_NOTCH_ORDER: ProviderId[] = ["claude", "codex", "grok"];

/// Provedores que aparecem no notch, na ordem (cada um abre o próprio card).
/// `chosen` é a lista de IAs ligadas pelo usuário, na ordem dele (spec 016).
export function notchProviders(snapshots: ProviderSnapshot[], chosen: ProviderId[] = DEFAULT_NOTCH_ORDER): ProviderId[] {
  // IA sem login há mais que o tempo do tema: o Rust marca `hidden` e ela
  // sai do notch (spec 011, FR-009 a FR-011).
  const visible = snapshots.filter((s) => !s.hidden);
  return chosen.filter((id) => {
    const s = find(visible, id);
    if (id === "claude" || id === "copilot") return s !== null;
    // Sem login, Codex e Grok também aparecem como "!" até sumir (spec 011).
    return cliInNotch(s) || (s !== null && isDisconnected(s));
  });
}

interface ContentProps {
  snapshots: ProviderSnapshot[];
  /** IAs no notch, na ordem; separado para dar para testar com 3 ou mais. */
  ids: ProviderId[];
  warningAt: number;
  criticalAt: number;
}

/// "+N" das IAs que não cabem (role="img": um nome num <span> genérico é
/// ignorado pelo leitor de tela).
function More({ more }: { more: number }) {
  return (
    <span className="notch__more" role="img" aria-label={`e mais ${more} IAs no card`}>
      +{more}
    </span>
  );
}

/// Anéis da Pílula e da Gota, lado a lado (até 3; spec 010, FR-007).
function Rings({ snapshots, ids, warningAt, criticalAt }: ContentProps) {
  const { shown, more } = shownProviders(snapshots, ids);
  const both = ids.length > 1;
  return (
    <>
      {shown.map((id) => (
        <span key={id} className="notch__provider" data-provider={id}>
          <ProviderPart snapshot={find(snapshots, id)!} warningAt={warningAt} criticalAt={criticalAt} both={both} />
        </span>
      ))}
      {more > 0 && <More more={more} />}
    </>
  );
}

/// Conteúdo da Gota (spec 006, história 3).
export function DropContent({ drop, ...props }: ContentProps & { drop?: NotchProps["drop"] }) {
  return (
    <main className="notch notch--drop">
      {drop && <DropShape {...drop} />}
      {props.ids.length === 0 && <span className="notch__drop-name">AI Notch</span>}
      <Rings {...props} />
    </main>
  );
}

/** Filtro "goo" do Líquido (spec 010, research.md R3). */
export const GOO_FILTER_ID = "notch-goo";

/// Furo na tela, Dividido e Líquido (spec 010): uma parte por IA, lado a
/// lado, cada uma com o próprio fundo. No Líquido, os fundos ficam numa
/// camada com o filtro que os liga como líquido.
export function PartsContent({
  shape,
  parts,
  ...props
}: ContentProps & { shape: PartsShape; parts: NonNullable<NotchProps["parts"]> }) {
  const { shown, more } = shownProviders(props.snapshots, props.ids);
  const both = props.ids.length > 1;
  type Item = { key: string; id: ProviderId | null };
  const items: Item[] = shown.map((id) => ({ key: id, id }));
  if (more > 0) items.push({ key: "more", id: null });
  if (items.length === 0) items.push({ key: "app", id: null });
  const xs = partXs(parts.width, items.length, parts.gap);
  const partWidth = (parts.width - (items.length - 1) * parts.gap) / items.length;
  // Distância até o centro: é para onde a parte vai ao sumir (Líquido).
  const toCenter = (x: number) => `${parts.width / 2 - (x + partWidth / 2)}px`;
  const place = (x: number): CSSProperties =>
    (parts.vertical
      ? { top: `${x}px`, height: `${partWidth}px`, left: 0, width: "100%", "--to-center-y": toCenter(x) }
      : { left: `${x}px`, width: `${partWidth}px`, "--to-center": toCenter(x) }) as unknown as CSSProperties;
  return (
    <main className={`notch notch--parts notch--${shape}`}>
      {shape === "liquid" && (
        <>
          <svg className="notch__goo-defs" width="0" height="0" aria-hidden="true" focusable="false">
            <filter
              id={GOO_FILTER_ID}
              {...(parts.vertical
                ? { x: "-50%", y: "-20%", width: "200%", height: "140%" }
                : { x: "-20%", y: "-50%", width: "140%", height: "200%" })}
            >
              <feGaussianBlur in="SourceGraphic" stdDeviation={6 * parts.scale} result="blur" />
              <feColorMatrix in="blur" type="matrix" values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 24 -10" />
            </filter>
          </svg>
          <span className="notch__blobs" aria-hidden="true">
            {items.map((item, i) => (
              <span key={item.key} className="notch__blob" style={place(xs[i])} />
            ))}
          </span>
        </>
      )}
      {items.map((item, i) => {
        if (item.key === "more") {
          return (
            <span key="more" className="notch__part" style={place(xs[i])}>
              <More more={more} />
            </span>
          );
        }
        if (item.id === null) {
          return (
            <span key="app" className="notch__part" style={place(xs[i])}>
              {/* No Furo não cabe o nome: o ícone do app leva o nome. Nas outras
                  formas, só o nome (spec 015, FR-003). */}
              {shape === "punch" ? (
                <img className="notch__icon" src={icon} alt="AI Notch" draggable={false} />
              ) : (
                <span className="notch__name">AI Notch</span>
              )}
            </span>
          );
        }
        const snapshot = find(props.snapshots, item.id)!;
        if (isDisconnected(snapshot)) {
          return (
            <span key={item.id} className="notch__part notch__provider" data-provider={item.id} style={place(xs[i])}>
              <Disconnected provider={item.id} />
            </span>
          );
        }
        if (!snapshot.ring) {
          // Sem anel: o mesmo sinal das outras formas (spec 017).
          return (
            <span key={item.id} className="notch__part notch__provider" data-provider={item.id} style={place(xs[i])}>
              <NoReading snapshot={snapshot} />
            </span>
          );
        }
        return (
          <span key={item.id} className="notch__part notch__provider" data-provider={item.id} style={place(xs[i])}>
            <ProviderPart
              snapshot={snapshot}
              warningAt={props.warningAt}
              criticalAt={props.criticalAt}
              both={both}
              inside={shape === "punch"}
            />
            {shape === "punch" && <ProviderLogo provider={item.id} className="notch__badge" />}
          </span>
        );
      })}
    </main>
  );
}

export function Notch({
  snapshots = [],
  warningAt = 70,
  criticalAt = 90,
  shape = "pill",
  now = Date.now(),
  drop,
  parts,
  order,
}: NotchProps) {
  const ids = notchProviders(snapshots, order);
  if (shape === "drop") {
    return <DropContent snapshots={snapshots} ids={ids} warningAt={warningAt} criticalAt={criticalAt} drop={drop} />;
  }
  if (hasParts(shape) && parts) {
    return (
      <PartsContent
        shape={shape}
        parts={parts}
        snapshots={snapshots}
        ids={ids}
        warningAt={warningAt}
        criticalAt={criticalAt}
      />
    );
  }
  if (shape === "card") {
    return (
      <main className="notch notch--card">
        <CardRows snapshots={snapshots} ids={ids} warningAt={warningAt} criticalAt={criticalAt} now={now} />
      </main>
    );
  }
  return (
    <main className="notch">
      {ids.length === 0 && <span className="notch__name">AI Notch</span>}
      <Rings snapshots={snapshots} ids={ids} warningAt={warningAt} criticalAt={criticalAt} />
    </main>
  );
}
