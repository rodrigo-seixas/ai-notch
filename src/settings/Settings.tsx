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
  ["dissolve", "Dissolver"],
];

export function Settings({ api }: { api: SettingsApi }) {
  const [view, setView] = useState<SettingsView | null>(null);
  const [failed, setFailed] = useState(false);
  const [actionError, setActionError] = useState(false);
  // Cancelar que não conseguiu voltar tudo: aviso próprio (FR-009).
  const [undoError, setUndoError] = useState(false);
  const [cancelling, setCancelling] = useState(false);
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
  const closing = useRef(false);
  const close = async () => {
    try {
      await api.closeWindow();
    } catch {
      setActionError(true);
    }
  };
  const cancel = async () => {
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
    await close();
    closing.current = false;
    setCancelling(false);
  };
  const cancelRef = useRef(cancel);
  cancelRef.current = cancel;
  useEffect(() => api.onCloseRequested(() => void cancelRef.current()), [api]);
  // Esc faz o mesmo que Cancelar, fora da gravação do atalho (que usa o Esc).
  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      void cancelRef.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const run = (action: Promise<SettingsView>) => {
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
            Não foi possível desfazer todas as mudanças. Tente Cancelar de novo ou clique em Salvar para manter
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
          <label className="row">
            <input
              type="checkbox"
              checked={view.visible}
              onChange={(e) => {
                touch("visible", e.target.checked);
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
                touch("autostart", e.target.checked);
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
              show(next);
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

        <section role="tabpanel" id="panel-providers" aria-labelledby="tab-providers" tabIndex={0} hidden={tab !== "providers"}>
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
            <button type="button" className="link" onClick={() => api.openPolicyLink("privacy").catch(() => setActionError(true))}>
              Política de privacidade
            </button>
            <button type="button" className="link" onClick={() => api.openPolicyLink("signing").catch(() => setActionError(true))}>
              Política de assinatura de código
            </button>
          </p>
        </section>
      </div>

      <footer className="settings__footer">
        <button type="button" disabled={cancelling} onClick={() => void cancel()}>
          Cancelar
        </button>
        <button type="button" className="primary" disabled={!dirty || cancelling} onClick={() => void close()}>
          Salvar
        </button>
      </footer>
    </main>
  );
}
