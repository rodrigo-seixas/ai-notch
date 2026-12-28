import { useEffect, useRef, useState } from "react";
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
  onChanged(apply: (view: SettingsView) => void): () => void;
}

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

  useEffect(() => {
    const apply = (next: SettingsView) => {
      revision.current += 1;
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

  return (
    <main className="settings">
      <h1>Configurações</h1>
      {actionError && (
        <p role="alert" className="error">
          Não foi possível aplicar a mudança. Tente de novo.
        </p>
      )}

      <section aria-labelledby="sec-notch">
        <h2 id="sec-notch">Notch</h2>
        <label className="row">
          <input
            type="checkbox"
            checked={view.visible}
            onChange={(e) => run(api.setVisible(e.target.checked))}
          />
          Mostrar o notch na tela
        </label>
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

      <section aria-labelledby="sec-appearance">
        <h2 id="sec-appearance">Aparência</h2>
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

      <section aria-labelledby="sec-providers">
        <h2 id="sec-providers">Provedores</h2>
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

      <section aria-labelledby="sec-windows">
        <h2 id="sec-windows">Windows</h2>
        <label className="row">
          <input
            type="checkbox"
            checked={view.autostart}
            onChange={(e) => run(api.setAutostart(e.target.checked))}
          />
          Iniciar com o Windows
        </label>
      </section>

      <section aria-labelledby="sec-about">
        <h2 id="sec-about">Sobre</h2>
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
      </section>
    </main>
  );
}
