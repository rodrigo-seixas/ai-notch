// Gravação do atalho de teclado nas Configurações (spec 004b, história 2;
// research.md R4; FR-006 a FR-010a).
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { SettingsView } from "./types";

export interface ShortcutApi {
  setShortcut(shortcut: string): Promise<SettingsView>;
  clearShortcut(): Promise<SettingsView>;
  pauseShortcut(): Promise<void>;
  resumeShortcut(): Promise<SettingsView>;
}

/** Teclas que o AltGr usa no ABNT2: Ctrl+Alt com elas é recusado. */
const ALTGR_KEYS = new Set(["Q", "W", "E", "C", "1", "2", "3", "4", "5", "6"]);

/** Tecla comum a partir de `KeyboardEvent.code` (posição física). */
export function keyFromCode(code: string): string | null {
  const letter = /^Key([A-Z])$/.exec(code);
  if (letter) return letter[1];
  const digit = /^Digit([0-9])$/.exec(code);
  if (digit) return digit[1];
  const fn = /^F([1-9]|1[0-9]|2[0-4])$/.exec(code);
  if (fn && fn[1] !== "12") return `F${fn[1]}`;
  return null;
}

const MODIFIER_CODES = /^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/;

export type Captured =
  | { kind: "modifier" }
  | { kind: "ok"; text: string }
  | { kind: "no-modifier" }
  | { kind: "altgr" }
  | { kind: "key" };

/** Lê uma tecla apertada durante a gravação, com as regras do FR-007. */
export function capture(e: {
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}): Captured {
  if (MODIFIER_CODES.test(e.code)) return { kind: "modifier" };
  const key = keyFromCode(e.code);
  if (!key) return { kind: "key" };
  const mods = [
    e.ctrlKey && "Ctrl",
    e.altKey && "Alt",
    e.shiftKey && "Shift",
    e.metaKey && "Win",
  ].filter(Boolean) as string[];
  if (mods.length === 0) return { kind: "no-modifier" };
  if (e.ctrlKey && e.altKey && ALTGR_KEYS.has(key)) return { kind: "altgr" };
  return { kind: "ok", text: [...mods, key].join("+") };
}

/** "Ctrl+Alt+N" → "Ctrl + Alt + N". */
export const formatShortcut = (text: string) => text.split("+").join(" + ");

const LOCAL_MESSAGES: Record<Exclude<Captured["kind"], "ok" | "modifier">, string> = {
  "no-modifier": "Use Ctrl, Alt, Shift ou Win junto com a tecla.",
  altgr: "Essa combinação é a do AltGr no teclado ABNT2. Escolha outra.",
  key: "Use uma letra, um número ou uma tecla de F1 a F24 (menos F12).",
};

export function ShortcutField({
  view,
  api,
  onView,
  onError,
}: {
  view: SettingsView;
  api: ShortcutApi;
  onView: (next: SettingsView) => void;
  onError: () => void;
}) {
  const [recording, setRecording] = useState(false);
  const [local, setLocal] = useState<string | null>(null);
  const recordButton = useRef<HTMLButtonElement | null>(null);
  const { shortcut, shortcutError } = view.appearance;
  // A tela saiu no meio da gravação: religa o atalho (o Rust também religa
  // quando a janela fecha).
  const recordingRef = useRef(false);
  recordingRef.current = recording;
  useEffect(
    () => () => {
      if (recordingRef.current) void api.resumeShortcut().catch(() => undefined);
    },
    [api],
  );

  const stop = (resume: boolean) => {
    setRecording(false);
    if (resume) api.resumeShortcut().then(onView, onError);
  };

  const start = () => {
    setLocal(null);
    setRecording(true);
    void api.pauseShortcut().catch(() => undefined);
  };

  const onKeyDown = (e: KeyboardEvent<HTMLButtonElement>) => {
    if (!recording) return;
    // Tab nunca é capturado: o foco sai e a gravação é cancelada (blur).
    if (e.code === "Tab") return;
    e.preventDefault();
    if (e.code === "Escape") {
      stop(true);
      return;
    }
    const got = capture(e);
    if (got.kind === "modifier") return;
    if (got.kind !== "ok") {
      setLocal(LOCAL_MESSAGES[got.kind]);
      return;
    }
    setLocal(null);
    setRecording(false);
    api.setShortcut(got.text).then(onView, onError);
  };

  const remove = () => {
    setLocal(null);
    api.clearShortcut().then((next) => {
      onView(next);
      // O botão "Remover" some: o foco volta para o de gravar.
      recordButton.current?.focus();
    }, onError);
  };

  const status =
    local ??
    (shortcutError === "in_use"
      ? "O atalho salvo está em uso por outro app e não está funcionando. Escolha outra combinação."
      : shortcutError === "refused"
        ? shortcut
          ? `Essa combinação está em uso por outro app. O atalho ${formatShortcut(shortcut)} continua valendo.`
          : "Essa combinação está em uso por outro app. Escolha outra."
        : shortcutError === "invalid"
          ? "Combinação não aceita."
          : "");

  return (
    <div className="shortcut">
      <p className="row" id="shortcut-current">
        Atalho para mostrar e esconder: {shortcut ? formatShortcut(shortcut) : "nenhum"}
      </p>
      <div className="row">
        <button
          type="button"
          ref={recordButton}
          aria-describedby="shortcut-current shortcut-hint"
          aria-pressed={recording}
          onClick={() => (recording ? stop(true) : start())}
          onKeyDown={onKeyDown}
          onBlur={() => recording && stop(true)}
        >
          {/* Rótulo fixo: o estado vem do aria-pressed e da dica abaixo. */}
          Gravar atalho
        </button>
        {shortcut && !recording && (
          <button type="button" onClick={remove}>
            Remover atalho
          </button>
        )}
      </div>
      <p id="shortcut-hint" className="row" aria-live="polite">
        {recording
          ? "Gravando: aperte a combinação, Esc cancela. Se nada aparecer, a combinação pode estar em uso por outro app."
          : ""}
      </p>
      {/* Sempre montado: o leitor de tela anuncia quando o texto entra. */}
      <p id="shortcut-warning" className="warning-text" role="status">
        {status}
      </p>
    </div>
  );
}
