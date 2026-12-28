import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { Info, Palette, Plug, Settings as SettingsIcon } from "lucide-react";
import { takeSnapshot, undoSteps, type Snapshot, type UndoStep } from "./snapshot";
import { ShortcutField, type ShortcutApi } from "./ShortcutField";
import type { SettingsView } from "./types";
import type { Effect, Shape, VisibilityMode } from "../notch/types";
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
  installUpdate(): Promise<SettingsView>;
  setVisibilityMode(mode: VisibilityMode): Promise<SettingsView>;
  setEffect(effect: Effect): Promise<SettingsView>;
  setRestOpacity(percent: number): Promise<SettingsView>;
  setShape(shape: Shape): Promise<SettingsView>;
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
  ["hover", "Escondido, aparece ao passar o mouse"],
];

const EFFECTS: [Effect, string][] = [
  ["none", "Nenhum"],
  ["fade", "Fade"],
  ["slide", "Deslizar"],
  ["zoom", "Zoom"],
  ["blur", "Desfoque"],
];

export function Settings({ api }: { api: SettingsApi }) {
  const [view, setView] = useState<SettingsView | null>(null);
  const [failed, setFailed] = useState(false);
  const [actionError, setActionError] = useState(false);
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

  useEffect(() => {
    const apply = (next: SettingsView) => {
      revision.current += 1;
      if (snapshot.current === null) snapshot.current = takeSnapshot(next);
      else {
        if (!touched.current.has("visible")) snapshot.current.visible = next.visible;
        if (!touched.current.has("autostart")) snapshot.current.autostart = next.autostart;
      }
      setView(next);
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
    api.setRestOpacity(percent).then(
      (next) => {
        if (seq !== opacitySeq.current) return;
        revision.current += 1;
        setView(next);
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

  latest.current = view;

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
      case "shortcut":
        return step.value === null ? api.clearShortcut() : api.setShortcut(step.value);
    }
  };
  const cancel = async () => {
    const current = latest.current;
    if (snapshot.current && current) {
      try {
        for (const step of undoSteps(snapshot.current, takeSnapshot(current))) {
          const next = await undo(step);
          revision.current += 1;
          setView(next);
        }
      } catch {
        setActionError(true);
        return;
      }
    }
    await api.closeWindow();
  };
  const cancelRef = useRef(cancel);
  cancelRef.current = cancel;
  useEffect(() => api.onCloseRequested(() => void cancelRef.current()), [api]);

  const run = (action: Promise<SettingsView>) => {
    action.then(
      (next) => {
        revision.current += 1;
        setView(next);
        setActionError(false);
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
  const dirty = snapshot.current !== null && undoSteps(snapshot.current, takeSnapshot(view)).length > 0;

  return (
    <main className="settings">
      <nav className="settings__nav" aria-label="Seções">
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
              <Icon aria-hidden="true" focusable="false" className="settings__icon" />
              <span>{label}</span>
            </button>
          ))}
        </div>
      </nav>

      <div className="settings__body">
        {actionError && (
          <p role="alert" className="error">
            Não foi possível aplicar a mudança. Tente de novo.
          </p>
        )}

        <section role="tabpanel" id="panel-general" aria-labelledby="tab-general" hidden={tab !== "general"}>
          <h2>Geral</h2>
          <label className="row">
            <input
              type="checkbox"
              checked={view.visible}
              onChange={(e) => {
                touched.current.add("visible");
                run(api.setVisible(e.target.checked));
              }}
            />
            Mostrar o notch na tela
          </label>
          <label className="row">
            <input
              type="checkbox"
              checked={view.autostart}
              onChange={(e) => {
                touched.current.add("autostart");
                run(api.setAutostart(e.target.checked));
              }}
            />
            Iniciar com o Windows
          </label>
          <ShortcutField
            view={view}
            api={api}
            onView={(next) => {
              revision.current += 1;
              setView(next);
              setActionError(false);
            }}
            onError={() => setActionError(true)}
          />
        </section>

        <section role="tabpanel" id="panel-appearance" aria-labelledby="tab-appearance" hidden={tab !== "appearance"}>
          <h2>Aparência</h2>
          <fieldset className="choices">
            <legend>Forma:</legend>
            {view.appearance.shapes.map(({ id, name }) => (
              <label key={id} className="row">
                <input
                  type="radio"
                  name="notch-shape"
                  value={id}
                  checked={view.appearance.shape === id}
                  onChange={() => run(api.setShape(id))}
                />
                {name}
              </label>
            ))}
            <p id="shape-hint" className="warning-text" role="status">
              {view.appearance.shapeHint ? "A gota aparece quando o notch encosta no topo ou na base." : ""}
            </p>
          </fieldset>
          <fieldset className="choices">
            <legend>Modo</legend>
            {MODES.map(([mode, text]) => (
              <label key={mode} className="row">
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
          </fieldset>
          <fieldset className="choices">
            <legend>Ao aparecer e sumir:</legend>
            {EFFECTS.map(([effect, text]) => (
              <label key={effect} className="row">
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
          </fieldset>
          <label className="row" htmlFor="rest-opacity">
            Opacidade em repouso: {opacityDraft ?? view.appearance.restOpacityPercent}%
          </label>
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
            {view.appearance.lowContrast
              ? "Com essa opacidade, o consumo pode ficar difícil de ler."
              : ""}
          </p>
          <div className="row" role="group" aria-labelledby="size-label">
            <span id="size-label" aria-live="polite">Tamanho: {view.scalePercent}%</span>
            <button
              type="button"
              onClick={() => run(api.changeSize(-1))}
              disabled={!view.canShrink}
              aria-label="Diminuir o notch"
            >
              −
            </button>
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
              onClick={() => run(api.changeSize(0))}
              disabled={view.isDefaultSize}
            >
              Tamanho padrão
            </button>
          </div>
          {view.warnings.length > 0 && (
            <ul className="warnings" role="status" aria-label="Avisos do tema">
              {view.warnings.map((w) => (
                <li key={w}>{w}</li>
              ))}
            </ul>
          )}
        </section>

        <section role="tabpanel" id="panel-providers" aria-labelledby="tab-providers" hidden={tab !== "providers"}>
          <h2>Provedores</h2>
          {view.providers.length === 0 && (
            <p className="row" role="status">
              Claude: sem dados
            </p>
          )}
          {view.providers.map((s) => (
            <p key={s.provider} className="row" role="status">
              {settingsLine(s, now)}
            </p>
          ))}
        </section>

        <section role="tabpanel" id="panel-about" aria-labelledby="tab-about" hidden={tab !== "about"}>
          <h2>Sobre</h2>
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
            <button type="button" className="link" onClick={() => void api.openPolicyLink("privacy")}>
              Política de privacidade
            </button>
            <button type="button" className="link" onClick={() => void api.openPolicyLink("signing")}>
              Política de assinatura de código
            </button>
          </p>
        </section>
      </div>

      <footer className="settings__footer">
        <button type="button" onClick={() => void cancel()}>
          Cancelar
        </button>
        <button type="button" className="primary" disabled={!dirty} onClick={() => void api.closeWindow()}>
          Salvar
        </button>
      </footer>
    </main>
  );
}
