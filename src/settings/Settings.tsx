import { useEffect, useState } from "react";
import type { SettingsView } from "./types";

// Tela de Configurações (spec 002, FR-022). O estado vem sempre do Rust: cada
// ação devolve a visão atualizada, e o evento `settings://changed` cobre o
// que muda por fora (atualização encontrada, segunda instância, etc.).
export interface SettingsApi {
  load(): Promise<SettingsView>;
  setVisible(visible: boolean): Promise<SettingsView>;
  changeSize(steps: number): Promise<SettingsView>;
  setAutostart(enabled: boolean): Promise<SettingsView>;
  installUpdate(): Promise<SettingsView>;
  onChanged(apply: (view: SettingsView) => void): () => void;
}

export function Settings({ api }: { api: SettingsApi }) {
  const [view, setView] = useState<SettingsView | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    api.load().then(setView, () => setFailed(true));
    return api.onChanged(setView);
  }, [api]);

  const run = (action: Promise<SettingsView>) => {
    action.then(setView, () => setFailed(true));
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
          <span id="size-label">Tamanho: {view.scalePercent}%</span>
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
          <ul className="warnings" aria-label="Avisos do tema">
            {view.warnings.map((w) => (
              <li key={w}>{w}</li>
            ))}
          </ul>
        )}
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
