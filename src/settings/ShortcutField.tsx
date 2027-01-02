// Atalho de teclado nas Configurações (spec 004b, história 2). Desde a spec
// 011 (research.md R2), o atalho é montado por campos de seleção, sem gravar
// teclas: caixas para os modificadores, a lista de teclas e a prévia.
import { useEffect, useRef, useState } from "react";
import type { SettingsView } from "./types";

export interface ShortcutApi {
  setShortcut(shortcut: string): Promise<SettingsView>;
  clearShortcut(): Promise<SettingsView>;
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
  "no-modifier": "Marque Ctrl, Alt, Shift ou Win junto com a tecla.",
  altgr: "Essa combinação é a do AltGr no teclado ABNT2. Escolha outra.",
  key: "Use uma letra, um número ou uma tecla de F1 a F24 (menos F12).",
};

/** Teclas da lista, na ordem: as mesmas aceitas desde a spec 004b. */
export const SHORTCUT_KEYS: string[] = [
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ",
  ..."0123456789",
  ...Array.from({ length: 24 }, (_, i) => `F${i + 1}`).filter((k) => k !== "F12"),
];

type Mod = "ctrl" | "alt" | "shift" | "win";
const MODS: [Mod, string][] = [
  ["ctrl", "Ctrl"],
  ["alt", "Alt"],
  ["shift", "Shift"],
  ["win", "Win"],
];

export interface Draft {
  mods: Record<Mod, boolean>;
  /** Tecla escolhida; vazio é "Nenhuma" (sem atalho). */
  key: string;
}

/** Campos a partir do texto canônico ("Ctrl+Alt+N"). */
export function draftFrom(shortcut: string | null): Draft {
  const parts = shortcut ? shortcut.split("+") : [];
  return {
    mods: {
      ctrl: parts.includes("Ctrl"),
      alt: parts.includes("Alt"),
      shift: parts.includes("Shift"),
      win: parts.includes("Win"),
    },
    key: parts.length > 0 ? parts[parts.length - 1] : "",
  };
}

/** Código físico da tecla, para reaproveitar as regras de `capture`. */
const codeOf = (key: string) => (/^[A-Z]$/.test(key) ? `Key${key}` : /^[0-9]$/.test(key) ? `Digit${key}` : key);

/** Texto canônico dos campos, ou o motivo de não valer (FR-005). */
export function draftText(d: Draft): Captured | null {
  if (d.key === "") return null;
  return capture({
    code: codeOf(d.key),
    ctrlKey: d.mods.ctrl,
    altKey: d.mods.alt,
    shiftKey: d.mods.shift,
    metaKey: d.mods.win,
  });
}

/** A escolha da tela ainda não é o atalho que está valendo? */
export function draftBlocked(d: Draft, shortcut: string | null): boolean {
  const got = draftText(d);
  if (got === null) return shortcut !== null;
  return got.kind !== "ok" || got.text !== shortcut;
}

export function ShortcutField({
  view,
  api,
  request,
  onView,
  onError,
  onBlocked,
}: {
  view: SettingsView;
  api: ShortcutApi;
  /** Registra o pedido para o Cancelar e o Salvar esperarem (spec 008, FR-006). */
  request: <T>(p: Promise<T>) => Promise<T>;
  onView: (next: SettingsView) => void;
  onError: () => void;
  /** Escolha que não está valendo (em uso, fora das regras): o Salvar fica desabilitado. */
  onBlocked: (blocked: boolean) => void;
}) {
  const { shortcut, shortcutError } = view.appearance;
  const [draft, setDraft] = useState<Draft>(() => draftFrom(shortcut));
  // Pedidos ao Rust: só a resposta do último vale (mudanças rápidas nas caixas).
  const seq = useRef(0);
  const [busy, setBusy] = useState(false);
  const busyRef = useRef(false);
  // Último texto que o Rust recusou: o aviso de "em uso" é só para ele.
  const [refused, setRefused] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const shortcutRef = useRef(shortcut);
  shortcutRef.current = shortcut;
  // O atalho mudou por fora (o Cancelar desfazendo, outra janela): os campos
  // voltam a mostrar o que está valendo, se não há pedido nosso a caminho.
  useEffect(() => {
    if (!busyRef.current) setDraft(draftFrom(shortcut));
  }, [shortcut]);
  const blocked = busy || draftBlocked(draft, shortcut);
  useEffect(() => onBlocked(blocked), [blocked, onBlocked]);

  const send = (asked: string | null, call: Promise<SettingsView>) => {
    const id = ++seq.current;
    busyRef.current = true;
    setBusy(true);
    setFailed(false);
    request(call).then(
      (next) => {
        if (id !== seq.current) return;
        busyRef.current = false;
        setBusy(false);
        setRefused(next.appearance.shortcutError === "refused" ? asked : null);
        onView(next);
      },
      () => {
        if (id !== seq.current) return;
        busyRef.current = false;
        setBusy(false);
        // Não deu para aplicar: os campos voltam ao que está valendo.
        setDraft(draftFrom(shortcutRef.current));
        setFailed(true);
        onError();
      },
    );
  };

  const choose = (next: Draft) => {
    setDraft(next);
    setFailed(false);
    const got = draftText(next);
    if (got === null) {
      if (shortcut !== null || busyRef.current) send(null, api.clearShortcut());
      return;
    }
    if (got.kind !== "ok") return;
    if (got.text === shortcut && !busyRef.current) return;
    send(got.text, api.setShortcut(got.text));
  };

  const got = draftText(draft);
  const local = got && got.kind !== "ok" && got.kind !== "modifier" ? LOCAL_MESSAGES[got.kind] : null;
  const pending = got?.kind === "ok" && got.text !== shortcut;
  const status =
    local ??
    (failed
      ? "Não foi possível aplicar o atalho. Tente de novo."
      : busy
        ? ""
        : shortcutError === "in_use" && !pending
          ? "O atalho salvo está em uso por outro app e não está funcionando. Escolha outra combinação."
          : pending && got.kind === "ok" && refused === got.text
            ? shortcut
              ? `Essa combinação está em uso por outro app. O atalho ${formatShortcut(shortcut)} continua valendo.`
              : "Essa combinação está em uso por outro app. Escolha outra."
            : pending && shortcutError === "invalid"
              ? "Combinação não aceita."
              : "");
  const preview = got?.kind === "ok" ? formatShortcut(got.text) : "nenhum";
  const keys = got?.kind === "ok" ? got.text.split("+") : [];
  // As caixas abrem pelo Alterar; com um aviso ou uma escolha que ainda não
  // vale, ficam abertas para o usuário ver o que falta.
  const [editing, setEditing] = useState(false);
  const open = editing || blocked || status !== "";

  return (
    <fieldset className="shortcut plain" aria-labelledby="shortcut-title">
      <div className="setting-row">
        <div className="setting-row__text">
          <h3 id="shortcut-title" className="card__title">
            Atalho para mostrar e esconder
          </h3>
          <p className="card__lead">Clique em Alterar e escolha as teclas do atalho.</p>
        </div>
        <div className="shortcut__summary">
          <span className="shortcut__keys" id="shortcut-current" aria-label={`Atalho: ${preview}`}>
            {keys.length === 0 ? (
              <span className="shortcut__none">Nenhum</span>
            ) : (
              keys.map((k, i) => (
                <span key={k} className="shortcut__chip-wrap">
                  {i > 0 && <span aria-hidden="true">+</span>}
                  <kbd>{k}</kbd>
                </span>
              ))
            )}
            {busy ? <span className="shortcut__busy"> (verificando...)</span> : null}
          </span>
          <button
            type="button"
            className="shortcut__edit"
            aria-expanded={open}
            aria-controls="shortcut-editor"
            onClick={() => setEditing(!editing)}
          >
            {editing ? "Concluir" : "Alterar"}
          </button>
          <button
            type="button"
            className="ghost shortcut__clear"
            aria-label="Remover o atalho"
            disabled={shortcut === null && keys.length === 0}
            onClick={() => choose({ ...draft, key: "" })}
          >
            ×
          </button>
        </div>
      </div>
      <div className="row shortcut__fields setting-row--divided" id="shortcut-editor" hidden={!open}>
        {MODS.map(([mod, label]) => (
          <label key={mod} className="shortcut__mod">
            <input
              type="checkbox"
              checked={draft.mods[mod]}
              onChange={(e) => choose({ ...draft, mods: { ...draft.mods, [mod]: e.target.checked } })}
            />
            {label}
          </label>
        ))}
        <span aria-hidden="true">+</span>
        <label className="shortcut__key">
          Tecla
          <select value={draft.key} onChange={(e) => choose({ ...draft, key: e.target.value })}>
            <option value="">Nenhuma</option>
            {SHORTCUT_KEYS.map((k) => (
              <option key={k} value={k}>
                {k}
              </option>
            ))}
          </select>
        </label>
      </div>
      {/* Sempre montado: o leitor de tela anuncia quando o texto entra. */}
      <p id="shortcut-warning" className="warning-text" role="status">
        {status}
      </p>
    </fieldset>
  );
}
