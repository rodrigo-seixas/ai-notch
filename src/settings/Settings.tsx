import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { CircleCheck, CircleHelp, CirclePause, CircleX, Clock, Info, Palette, Plug, RotateCcw, Check, ChevronDown, ChevronUp, Settings as SettingsIcon } from "lucide-react";
import { Preview } from "./Preview";
import { ShapeIcon } from "./ShapeIcon";
import { takeSnapshot, undoSteps, type Snapshot, type UndoStep } from "./snapshot";
import { ShortcutField, type ShortcutApi } from "./ShortcutField";
import type { NotchProviderChoice, SettingsView } from "./types";
import type { Effect, Shape, VisibilityMode, WeekRing } from "../notch/types";
import { ProviderLogo } from "../notch/ProviderLogo";
import { PROVIDER_NAMES, isStarting, type ProviderSnapshot } from "../notch/provider";
import { settingsLine } from "../notch/usageText";

// Tela de Configurações (spec 002, FR-022). O estado vem sempre do Rust: cada
// ação devolve a visão atualizada, e o evento `settings://changed` cobre o
// que muda por fora (atualização encontrada, segunda instância, etc.). Ao
// voltar o foco para a tela, o estado é lido de novo: o "Iniciar com o
// Windows" pode ter mudado nas Configurações do Windows.
export interface SettingsApi extends ShortcutApi {
  load(): Promise<SettingsView>;
  setVisible(visible: boolean): Promise<SettingsView>;
  changeSize(steps: number): Promise<SettingsView>;
  setAutostart(enabled: boolean): Promise<SettingsView>;
  setAutoUpdate(enabled: boolean): Promise<SettingsView>;
  /** Esconder com um app em tela cheia (spec 022). */
  setHideInFullscreen(enabled: boolean): Promise<SettingsView>;
  installUpdate(): Promise<SettingsView>;
  setVisibilityMode(mode: VisibilityMode): Promise<SettingsView>;
  setEffect(effect: Effect): Promise<SettingsView>;
  setRestOpacity(percent: number): Promise<SettingsView>;
  setShape(shape: Shape): Promise<SettingsView>;
  setWeekRing(style: WeekRing): Promise<SettingsView>;
  /** Quais IAs aparecem no notch e em que ordem (spec 016). */
  setNotchProviders(list: NotchProviderChoice[]): Promise<SettingsView>;
  /** Tamanho exato, usado pelo Cancelar (spec 008). */
  setScaleExact(scale: number): Promise<SettingsView>;
  openPolicyLink(kind: "privacy" | "signing"): Promise<void>;
  /** Fecha a janela de vez (depois de Salvar ou do Cancelar). */
  closeWindow(): Promise<void>;
  /** X da janela: o handler decide se fecha (spec 008, research.md R3). */
  onCloseRequested(handler: () => void): () => void;
  onChanged(apply: (view: SettingsView) => void): () => void;
}

type Tab = "general" | "appearance" | "providers" | "about";

// Textos de contracts/appearance-ipc.md (spec 004).
const MODES: [VisibilityMode, string][] = [
  ["always", "Sempre visível"],
  ["hover", "Ao passar o mouse"],
];

const WEEK_RINGS: [WeekRing, string][] = [
  ["solid", "Contínuo"],
  ["dotted", "Pontilhado"],
];

/** Limites do slider de tamanho, em % do padrão (os mesmos do Rust: 50% a 175%). */
const MIN_SIZE = 50;
const MAX_SIZE = 175;

const EFFECTS: [Effect, string][] = [
  ["none", "Nenhum"],
  ["fade", "Fade"],
  ["slide", "Deslizar"],
  ["zoom", "Zoom"],
  ["blur", "Desfoque"],
  ["dissolve", "Dissolver"],
];

/// Estado da IA nos Provedores (spec 011, research.md R3).
export function connection(s: ProviderSnapshot): "connected" | "disconnected" | "checking" | "noData" {
  if (isStarting(s)) return "checking";
  if (s.status === "needsAuth") return "disconnected";
  if (s.status === "none" && s.noneReason !== "nothingMeasured") return "disconnected";
  // Nunca leu nada (falha de rede, resposta estranha): não diz que está
  // conectado sem saber (princípio III).
  if (s.status === "error") return "noData";
  return "connected";
}

const CONNECTION = {
  connected: { Icon: CircleCheck, label: "Conectado" },
  disconnected: { Icon: CircleX, label: "Não conectado" },
  checking: { Icon: Clock, label: "Verificando" },
  noData: { Icon: CircleHelp, label: "Sem dados" },
  off: { Icon: CirclePause, label: "Leitura desligada" },
} as const;

/// Provedores (spec 011; spec 016): uma linha por IA, na ordem do notch,
/// com o estado e, em colunas na mesma linha, se aparece no notch e as setas
/// da ordem. Quantas aparecem: as ligadas. Pelo menos uma fica ligada.
function ProviderTable({
  list,
  snapshots,
  now,
  onChange,
}: {
  list: NotchProviderChoice[];
  snapshots: ProviderSnapshot[];
  now: number;
  onChange: (list: NotchProviderChoice[]) => void;
}) {
  const shownCount = list.filter((p) => p.shown).length;
  const toggle = (i: number) => onChange(list.map((p, j) => (j === i ? { ...p, shown: !p.shown } : p)));
  const move = (i: number, delta: number) => {
    const next = [...list];
    [next[i], next[i + delta]] = [next[i + delta], next[i]];
    onChange(next);
  };
  return (
    <div className="card">
      <div className="provider-table__head" aria-hidden="true">
        <span>IA</span>
        <span>Estado</span>
        <span>No notch</span>
        <span>Ordem</span>
      </div>
      <ol className="provider-rows" aria-label="IAs">
        {list.map((p, i) => {
          const name = PROVIDER_NAMES[p.id];
          const snapshot = snapshots.find((s) => s.provider === p.id);
          // Toda IA da lista tem linha, mesmo sem retrato ("verificando"):
          // pular uma linha desalinharia as setas de ordem (revisão de QA).
          const last = p.shown && shownCount === 1;
          return (
            <ProviderRow key={p.id} id={p.id} snapshot={snapshot} off={!p.shown} now={now}>
              <span className="provider-row__show">
                <input
                  type="checkbox"
                  checked={p.shown}
                  aria-label={`Mostrar ${name} no notch`}
                  aria-disabled={last}
                  aria-describedby={last ? "notch-providers-last" : undefined}
                  title={last ? "Pelo menos uma IA fica no notch." : undefined}
                  onChange={() => {
                    if (!last) toggle(i);
                  }}
                />
              </span>
              <span className="provider-row__move">
                <button
                  type="button"
                  className="ghost"
                  aria-label={`Subir ${name}`}
                  aria-disabled={i === 0}
                  onClick={() => {
                    if (i > 0) move(i, -1);
                  }}
                >
                  <ChevronUp aria-hidden="true" />
                </button>
                <button
                  type="button"
                  className="ghost"
                  aria-label={`Descer ${name}`}
                  aria-disabled={i === list.length - 1}
                  onClick={() => {
                    if (i < list.length - 1) move(i, 1);
                  }}
                >
                  <ChevronDown aria-hidden="true" />
                </button>
              </span>
            </ProviderRow>
          );
        })}
      </ol>
      <p id="notch-providers-last" className="card__lead" hidden={shownCount !== 1}>
        Pelo menos uma IA fica no notch.
      </p>
    </div>
  );
}

/// Linha de uma IA: ícone oficial, nome, última leitura em letra pequena,
/// o estado e as colunas do notch (spec 011, FR-007; spec 016).
function ProviderRow({
  id,
  snapshot,
  off,
  now,
  children,
}: {
  id: ProviderSnapshot["provider"];
  snapshot: ProviderSnapshot | undefined;
  /** Desligada: o app não lê o consumo dela (spec 023). */
  off: boolean;
  now: number;
  children?: ReactNode;
}) {
  const name = PROVIDER_NAMES[id];
  const state = off ? "off" : snapshot ? connection(snapshot) : "checking";
  const { Icon, label } = CONNECTION[state];
  // A linha de estado da spec 003, sem o nome (que já está ao lado).
  // O "conectado" já está no ícone: fica só a leitura.
  const detail = off
    ? "desligada, sem leitura"
    : snapshot
    ? settingsLine(snapshot, now).replace(`${name}: `, "").replace(/^conectado, /, "")
    : "sem dados";
  return (
    <li className="provider-row" data-provider={id}>
      <ProviderLogo provider={id} className="provider-row__logo" />
      <span className="provider-row__text">
        <span className="provider-row__name">{name}</span>
        <span className="provider-row__detail" role="status">
          {detail}
        </span>
      </span>
      <span className={`provider-row__state provider-row__state--${state}`} role="img" aria-label={label} title={label}>
        <Icon aria-hidden="true" focusable="false" />
      </span>
      {children}
    </li>
  );
}

/// Aviso de forma desenhada como Pílula (spec 006; spec 014, FR-003).
/// Só a Gota solta na tela vira pílula (spec 016: nas laterais, todas valem).
function shapeHintText(): string {
  return "A gota aparece quando o notch encosta numa borda da tela.";
}

export function Settings({ api }: { api: SettingsApi }) {
  const [view, setView] = useState<SettingsView | null>(null);
  const [failed, setFailed] = useState(false);
  const [actionError, setActionError] = useState(false);
  // Cancelar que não conseguiu voltar tudo: aviso próprio (FR-009).
  const [undoError, setUndoError] = useState(false);
  const [cancelling, setCancelling] = useState(false);
  // Atalho escolhido que não está valendo: o Salvar espera (spec 011, FR-005).
  const [shortcutBlocked, setShortcutBlocked] = useState(false);
  // A idade nas linhas dos provedores ("lido há 3 min") anda a cada 30 s.
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const id = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => window.clearInterval(id);
  }, []);
  // Conta as mudanças: uma leitura antiga não sobrescreve um evento mais novo.
  const revision = useRef(0);
  const [tab, setTab] = useState<Tab>("general");
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);
  // Retrato da abertura: referência do Cancelar (spec 008, FR-006).
  const snapshot = useRef<Snapshot | null>(null);
  const latest = useRef<SettingsView | null>(null);
  // Visível e início com o Windows também mudam por fora (bandeja, atalho,
  // Configurações do Windows). Sem mexer neles na tela, o valor de fora vira
  // a referência, para o Cancelar não desfazer o que a tela não mudou (FR-008).
  const touched = useRef(new Set<"visible" | "autostart">());
  const touch = (key: "visible" | "autostart", value: boolean) => {
    // Voltou ao valor da abertura: deixa de contar como mudança da tela.
    if (snapshot.current && snapshot.current[key] === value) touched.current.delete(key);
    else touched.current.add(key);
  };
  // Ações em andamento: o Cancelar espera todas antes de calcular o que desfazer.
  const pending = useRef(new Set<Promise<unknown>>());
  const track = <T,>(p: Promise<T>): Promise<T> => {
    pending.current.add(p);
    const done = () => pending.current.delete(p);
    p.then(done, done);
    return p;
  };
  const show = (next: SettingsView) => {
    latest.current = next;
    setView(next);
  };

  useEffect(() => {
    const apply = (next: SettingsView) => {
      revision.current += 1;
      if (snapshot.current === null) snapshot.current = takeSnapshot(next);
      else {
        if (!touched.current.has("visible")) snapshot.current.visible = next.visible;
        if (!touched.current.has("autostart")) snapshot.current.autostart = next.autostart;
      }
      show(next);
      setFailed(false);
    };
    const load = () => {
      const asked = revision.current;
      api.load().then(
        (next) => {
          if (revision.current === asked) apply(next);
        },
        () => setFailed(true),
      );
    };
    const stop = api.onChanged(apply);
    load();
    window.addEventListener("focus", load);
    return () => {
      stop();
      window.removeEventListener("focus", load);
    };
  }, [api]);

  // Opacidade arrastada ou nas setas: o controle mostra o valor na hora e só
  // a resposta do último passo vale (respostas fora de ordem são descartadas).
  const [opacityDraft, setOpacityDraft] = useState<number | null>(null);
  const opacitySeq = useRef(0);
  const changeOpacity = (percent: number) => {
    setOpacityDraft(percent);
    const seq = ++opacitySeq.current;
    track(api.setRestOpacity(percent)).then(
      (next) => {
        if (seq !== opacitySeq.current) return;
        revision.current += 1;
        show(next);
        setOpacityDraft(null);
        setActionError(false);
      },
      () => {
        if (seq !== opacitySeq.current) return;
        setOpacityDraft(null);
        setActionError(true);
      },
    );
  };

  // Tamanho arrastado no slider (spec 015): mesma regra da opacidade, para o
  // marcador não voltar ao valor antigo e uma resposta atrasada não valer.
  const [scaleDraft, setScaleDraft] = useState<number | null>(null);
  const scaleSeq = useRef(0);
  const changeScale = (percent: number) => {
    setScaleDraft(percent);
    const seq = ++scaleSeq.current;
    // O % é do padrão (100% = escala 1,15); o Rust guarda a escala.
    track(api.setScaleExact((percent * (view?.defaultScale ?? 1.15)) / 100)).then(
      (next) => {
        if (seq !== scaleSeq.current) return;
        revision.current += 1;
        show(next);
        setScaleDraft(null);
        setActionError(false);
      },
      () => {
        if (seq !== scaleSeq.current) return;
        setScaleDraft(null);
        setActionError(true);
      },
    );
  };

  // Cancelar e X: volta cada preferência mudada ao valor da abertura e fecha.
  // Se algum passo falhar, a tela fica aberta com o aviso (FR-009).
  const undo = (step: UndoStep): Promise<SettingsView> => {
    switch (step.kind) {
      case "visible":
        return api.setVisible(step.value);
      case "mode":
        return api.setVisibilityMode(step.value);
      case "shape":
        return api.setShape(step.value);
      case "weekRing":
        return api.setWeekRing(step.value);
      case "effect":
        return api.setEffect(step.value);
      case "opacity":
        return api.setRestOpacity(step.value);
      case "scale":
        return api.setScaleExact(step.value);
      case "autostart":
        return api.setAutostart(step.value);
      case "autoUpdate":
        return api.setAutoUpdate(step.value);
      case "hideInFullscreen":
        return api.setHideInFullscreen(step.value);
      case "shortcut":
        return step.value === null ? api.clearShortcut() : api.setShortcut(step.value);
      case "notchProviders":
        return api.setNotchProviders(step.value);
    }
  };
  // Salvar (spec 011, FR-001 e FR-002): as mudanças já valem; o estado
  // atual vira a referência do Cancelar, e a tela continua aberta.
  const [saved, setSaved] = useState(false);
  const savedTimer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(savedTimer.current), []);
  const save = async () => {
    await Promise.allSettled([...pending.current]);
    if (latest.current) snapshot.current = takeSnapshot(latest.current);
    touched.current.clear();
    setUndoError(false);
    setSaved(true);
    window.clearTimeout(savedTimer.current);
    savedTimer.current = window.setTimeout(() => setSaved(false), 4000);
  };
  const closing = useRef(false);
  const close = async () => {
    try {
      await api.closeWindow();
    } catch {
      setActionError(true);
    }
  };
  // Descartar (spec 015, FR-007): desfaz e a tela continua aberta. Esc e o X
  // desfazem e fecham, como o Cancelar de antes.
  const cancel = async (closeAfter = true) => {
    if (closing.current) return;
    closing.current = true;
    setCancelling(true);
    try {
      await Promise.allSettled([...pending.current]);
      const start = latest.current;
      if (snapshot.current && start) {
        let current = start;
        for (const step of undoSteps(snapshot.current, takeSnapshot(current))) {
          current = await undo(step);
          revision.current += 1;
          show(current);
        }
        // Os comandos não rejeitam quando o sistema recusa (atalho em uso,
        // início com o Windows): confere se voltou mesmo (FR-009).
        if (undoSteps(snapshot.current, takeSnapshot(current)).length > 0) throw new Error("undo");
      }
    } catch {
      setUndoError(true);
      setActionError(false);
      closing.current = false;
      setCancelling(false);
      return;
    }
    if (closeAfter) await close();
    else {
      touched.current.clear();
      setUndoError(false);
    }
    closing.current = false;
    setCancelling(false);
  };
  const cancelRef = useRef(cancel);
  cancelRef.current = cancel;
  useEffect(() => api.onCloseRequested(() => void cancelRef.current()), [api]);
  // Esc faz o mesmo que Cancelar (uma lista aberta consome o próprio Esc).
  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      void cancelRef.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const run = (action: Promise<SettingsView>) => {
    setSaved(false);
    track(action).then(
      (next) => {
        revision.current += 1;
        show(next);
        setActionError(false);
        setUndoError(false);
      },
      () => setActionError(true),
    );
  };

  if (failed) {
    return (
      <main className="settings">
        <p role="alert">Não foi possível carregar as configurações. Feche e abra de novo.</p>
      </main>
    );
  }
  if (!view) {
    return <main className="settings" aria-busy="true" />;
  }

  const tabs: { id: Tab; label: string; Icon: typeof SettingsIcon }[] = [
    { id: "general", label: "Geral", Icon: SettingsIcon },
    { id: "appearance", label: "Aparência", Icon: Palette },
    { id: "providers", label: "Provedores", Icon: Plug },
    { id: "about", label: "Sobre", Icon: Info },
  ];
  const onTabKey = (e: KeyboardEvent<HTMLButtonElement>, index: number) => {
    const last = tabs.length - 1;
    const next =
      e.key === "ArrowDown" ? (index === last ? 0 : index + 1)
      : e.key === "ArrowUp" ? (index === 0 ? last : index - 1)
      : e.key === "Home" ? 0
      : e.key === "End" ? last
      : null;
    if (next === null) return;
    e.preventDefault();
    setTab(tabs[next].id);
    tabRefs.current[next]?.focus();
  };
  const shown = opacityDraft === null ? view : { ...view, appearance: { ...view.appearance, restOpacityPercent: opacityDraft } };
  const dirty = snapshot.current !== null && undoSteps(snapshot.current, takeSnapshot(shown)).length > 0;

  return (
    <main className="settings">
      <nav className="settings__nav">
        <h1>Configurações</h1>
        <div role="tablist" aria-orientation="vertical" aria-label="Seções das Configurações">
          {tabs.map(({ id, label, Icon }, index) => (
            <button
              key={id}
              ref={(el) => {
                tabRefs.current[index] = el;
              }}
              type="button"
              role="tab"
              id={`tab-${id}`}
              aria-selected={tab === id}
              aria-controls={`panel-${id}`}
              tabIndex={tab === id ? 0 : -1}
              className="settings__tab"
              onClick={() => setTab(id)}
              onKeyDown={(e) => onTabKey(e, index)}
            >
              {/* Quadrado colorido com relevo (spec 010, research.md R6). */}
              <span className={`settings__tile settings__tile--${id}`} aria-hidden="true">
                <Icon aria-hidden="true" focusable="false" className="settings__icon" />
              </span>
              <span>{label}</span>
            </button>
          ))}
        </div>
      </nav>

      <div className="settings__body">
        {undoError && (
          <p role="alert" className="error">
            Não foi possível desfazer todas as mudanças. Tente Descartar de novo ou clique em Salvar alterações para manter
            como está.
          </p>
        )}
        {actionError && (
          <p role="alert" className="error">
            Não foi possível aplicar a mudança. Tente de novo.
          </p>
        )}

        <section role="tabpanel" id="panel-general" aria-labelledby="tab-general" hidden={tab !== "general"}>
          <h2>Geral</h2>
          <p className="section-lead">Como o notch aparece e o atalho para chamá-lo.</p>
          {/* Layout da imagem do Rodrigo (01/01/2027): título e explicação à
              esquerda, chave à direita, como os cartões da Aparência. */}
          <div className="card">
            <label className="setting-row">
              <span className="setting-row__text">
                <span className="card__title">Mostrar o notch na tela</span>
                <span className="card__lead" id="visible-lead">
                  Exibe o indicador flutuante na borda da tela.
                </span>
              </span>
              <input
                type="checkbox"
                role="switch"
                className="switch"
                aria-describedby="visible-lead"
                checked={view.visible}
                onChange={(e) => {
                  touch("visible", e.target.checked);
                  run(api.setVisible(e.target.checked));
                }}
              />
            </label>
            <label className="setting-row setting-row--divided">
              <span className="setting-row__text">
                <span className="card__title">Esconder com um app em tela cheia</span>
                <span className="card__lead" id="fullscreen-lead">
                  Jogos, vídeos e apresentações ficam sem o notch por cima. Ele volta quando você sai da tela cheia.
                </span>
              </span>
              <input
                type="checkbox"
                role="switch"
                className="switch"
                aria-describedby="fullscreen-lead"
                checked={view.hideInFullscreen}
                onChange={(e) => run(api.setHideInFullscreen(e.target.checked))}
              />
            </label>
            <label className="setting-row setting-row--divided">
              <span className="setting-row__text">
                <span className="card__title">Iniciar com o Windows</span>
                <span className="card__lead" id="autostart-lead">
                  Abre o AI Notch automaticamente em segundo plano ao ligar o PC.
                </span>
              </span>
              <input
                type="checkbox"
                role="switch"
                className="switch"
                aria-describedby="autostart-lead"
                checked={view.autostart}
                onChange={(e) => {
                  touch("autostart", e.target.checked);
                  run(api.setAutostart(e.target.checked));
                }}
              />
            </label>
          </div>
          <div className="card">
            <ShortcutField
              view={view}
              api={api}
              onView={(next) => {
                revision.current += 1;
                show(next);
                setActionError(false);
              }}
              onError={() => setActionError(true)}
              onBlocked={setShortcutBlocked}
              request={track}
            />
          </div>
        </section>

        <section role="tabpanel" id="panel-appearance" aria-labelledby="tab-appearance" hidden={tab !== "appearance"}>
          <h2>Aparência</h2>
          <p className="section-lead">Personalize o formato, o comportamento e a animação do AI Notch na sua tela.</p>
          {view.preview && (
            <Preview state={view.preview} snapshots={view.providers} now={now} />
          )}
          <div className="card">
            <fieldset className="plain">
              <legend className="card__title">Forma do notch</legend>
              <p className="card__lead">Escolha como o indicador se integra à borda do monitor.</p>
              <div className="shape-grid">
                {view.appearance.shapes.map(({ id, name }) => (
                  <label key={id} className="shape-card">
                    <input
                      type="radio"
                      name="notch-shape"
                      value={id}
                      checked={view.appearance.shape === id}
                      onChange={() => run(api.setShape(id))}
                    />
                    <ShapeIcon shape={id} />
                    {name}
                  </label>
                ))}
              </div>
              <p id="shape-hint" className="warning-text" role="status">
                {view.appearance.shapeHint ? shapeHintText() : ""}
              </p>
            </fieldset>
            <div className="setting-row--divided">
              <fieldset className="plain">
                <legend className="card__title">Ao aparecer e sumir</legend>
                <p className="card__lead">Transição usada quando o notch entra ou sai da tela.</p>
                <div className="chips">
                  {EFFECTS.map(([effect, text]) => (
                    <label key={effect} className="chip">
                      <input
                        type="radio"
                        name="reveal-effect"
                        value={effect}
                        checked={view.appearance.effect === effect}
                        onChange={() => run(api.setEffect(effect))}
                      />
                      {text}
                    </label>
                  ))}
                </div>
              </fieldset>
            </div>
          </div>
          <div className="card">
            <div className="setting-row" role="radiogroup" aria-labelledby="week-ring-title">
              <div className="setting-row__text">
                <h3 id="week-ring-title" className="card__title">
                  Anel da semana
                </h3>
                <p className="card__lead">Fica em volta do anel da sessão, no Claude e no Codex pago.</p>
              </div>
              <div className="segmented">
                {WEEK_RINGS.map(([id, name]) => (
                  <label key={id}>
                    <input
                      type="radio"
                      name="week-ring"
                      value={id}
                      checked={view.appearance.weekRing === id}
                      onChange={() => run(api.setWeekRing(id))}
                    />
                    {name}
                  </label>
                ))}
              </div>
            </div>
            <div className="setting-row setting-row--divided" role="radiogroup" aria-labelledby="mode-title">
              <div className="setting-row__text">
                <h3 id="mode-title" className="card__title">
                  Modo de exibição
                </h3>
                <p className="card__lead">Defina se o notch fica fixo ou escondido até passar o mouse.</p>
              </div>
              <div className="segmented">
                {MODES.map(([mode, text]) => (
                  <label key={mode}>
                    <input
                      type="radio"
                      name="visibility-mode"
                      value={mode}
                      checked={view.appearance.mode === mode}
                      onChange={() => run(api.setVisibilityMode(mode))}
                    />
                    {text}
                  </label>
                ))}
              </div>
            </div>
          </div>
          <div className="card">
            <div className="slider-row">
              <div className="slider-row__head">
                <label htmlFor="rest-opacity">Opacidade em repouso</label>
                <output className="value-chip" htmlFor="rest-opacity">
                  {opacityDraft ?? view.appearance.restOpacityPercent}%
                </output>
              </div>
              <input
                id="rest-opacity"
                type="range"
                min={30}
                max={100}
                step={10}
                value={opacityDraft ?? view.appearance.restOpacityPercent}
                aria-valuetext={`${opacityDraft ?? view.appearance.restOpacityPercent}%`}
                aria-describedby={view.appearance.lowContrast ? "rest-opacity-warning" : undefined}
                onChange={(e) => changeOpacity(Number(e.target.value))}
              />
              {/* Sempre montado: o leitor de tela anuncia quando o texto entra. */}
              <p id="rest-opacity-warning" className="warning-text" role="status">
                {view.appearance.lowContrast ? "Com essa opacidade, o consumo pode ficar difícil de ler." : ""}
              </p>
            </div>
            <div className="slider-row setting-row--divided" role="group" aria-labelledby="size-label">
              <div className="slider-row__head">
                <label id="size-label" htmlFor="notch-size">
                  Tamanho
                </label>
                <div className="size-buttons">
                  <button
                    type="button"
                    onClick={() => run(api.changeSize(-1))}
                    disabled={!view.canShrink}
                    aria-label="Diminuir o notch"
                  >
                    −
                  </button>
                  <output className="value-chip" htmlFor="notch-size" aria-live="polite">
                    {scaleDraft ?? view.scalePercent}%
                  </output>
                  <button
                    type="button"
                    onClick={() => run(api.changeSize(1))}
                    disabled={!view.canGrow}
                    aria-label="Aumentar o notch"
                  >
                    +
                  </button>
                  <button
                    type="button"
                    className="ghost"
                    onClick={() => run(api.changeSize(0))}
                    disabled={view.isDefaultSize}
                    aria-label="Tamanho padrão"
                  >
                    <RotateCcw aria-hidden="true" className="size-buttons__reset" />
                    Padrão
                  </button>
                </div>
              </div>
              <input
                id="notch-size"
                type="range"
                min={MIN_SIZE}
                max={MAX_SIZE}
                step={5}
                value={scaleDraft ?? view.scalePercent}
                aria-valuetext={`${scaleDraft ?? view.scalePercent}%`}
                aria-describedby={view.fittedPercent != null ? "size-fitted" : undefined}
                onChange={(e) => changeScale(Number(e.target.value))}
              />
              {/* Sempre montado: o leitor de tela anuncia quando o texto entra. */}
              <p id="size-fitted" className="card__lead" role="status">
                {view.fittedPercent != null
                  ? `O notch está em ${view.fittedPercent}% para caber inteiro nesta tela.`
                  : ""}
              </p>
            </div>
          </div>
          {view.warnings.length > 0 && (
            <ul className="warnings" role="status" aria-label="Avisos do tema">
              {view.warnings.map((w) => (
                <li key={w}>{w}</li>
              ))}
            </ul>
          )}
        </section>

        <section role="tabpanel" id="panel-providers" aria-labelledby="tab-providers" tabIndex={0} hidden={tab !== "providers"}>
          <h2>Provedores</h2>
          <p className="section-lead">
            As IAs que o AI Notch acompanha, o estado de cada uma e quais aparecem no notch, na ordem da lista. Uma IA
            ligada só aparece no notch quando tem algo a mostrar: sem login, ela mostra o "!" por alguns minutos e some.
            Com "No notch" desmarcado, a IA sai do notch e o app para de ler o consumo dela.
          </p>
          <ProviderTable
            list={view.notchProviders}
            snapshots={view.providers}
            now={now}
            onChange={(list) => run(api.setNotchProviders(list))}
          />
        </section>

        <section role="tabpanel" id="panel-about" aria-labelledby="tab-about" hidden={tab !== "about"}>
          <h2>Sobre</h2>
          <p className="section-lead">Versão, atualizações e políticas.</p>
          <div className="card">
            <p className="row">AI Notch v{view.version}</p>
            <label className="row">
              <input
                type="checkbox"
                checked={view.autoUpdate}
                aria-describedby="auto-update-help"
                onChange={(e) => run(api.setAutoUpdate(e.target.checked))}
              />
              Procurar atualizações automaticamente
            </label>
            <p id="auto-update-help" className="muted">
              Desligada, o AI Notch não consulta o GitHub. Para atualizar, baixe a versão nova pela página de releases.
            </p>
            {view.update ? (
              <button
                type="button"
                onClick={() => run(api.installUpdate())}
                disabled={!view.update.enabled}
              >
                {view.update.label}
              </button>
            ) : (
              <p className="muted">Você está na versão mais recente.</p>
            )}
            <p className="row">
              <button type="button" className="link" onClick={() => api.openPolicyLink("privacy").catch(() => setActionError(true))}>
                Política de privacidade
              </button>
              <button type="button" className="link" onClick={() => api.openPolicyLink("signing").catch(() => setActionError(true))}>
                Política de assinatura de código
              </button>
            </p>
          </div>
        </section>
      </div>

      <footer className="settings__footer">
        {/* Sempre montado: o leitor de tela anuncia quando o texto entra. */}
        <span className={`settings__saved${dirty ? " settings__saved--pending" : ""}`} role="status">
          {dirty ? "Alterações pendentes" : saved ? "Alterações salvas" : ""}
        </span>
        <button
          type="button"
          className="ghost"
          // aria-disabled (não disabled): o foco fica no botão quando o
          // Descartar termina (spec 015, FR-008).
          aria-disabled={!dirty || cancelling}
          onClick={() => {
            if (dirty && !cancelling) void cancel(false);
          }}
        >
          Descartar
        </button>
        <button
          type="button"
          className="primary"
          disabled={!dirty || cancelling || shortcutBlocked}
          onClick={() => void save()}
        >
          <Check aria-hidden="true" className="settings__save-icon" />
          Salvar alterações
        </button>
      </footer>
    </main>
  );
}
