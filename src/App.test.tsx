import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { codexSnapshot, defaultState, okSnapshot } from "./notch/fixtures";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ hide: vi.fn(), startDragging: vi.fn(() => Promise.resolve()) }),
}));

const { default: App, CARD_DELAY_MS } = await import("./App");

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const openState = { ...defaultState, card: { x: 0, y: 60, width: 280, height: 150, side: "below" } };

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation((cmd: string, args?: { open?: boolean }) => {
    if (cmd === "get_notch_state") return Promise.resolve(defaultState);
    if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
    if (cmd === "set_card_open") return Promise.resolve(args?.open ? openState : defaultState);
    return Promise.resolve(null);
  });
});

afterEach(() => vi.useRealTimers());

async function render() {
  const el = document.createElement("div");
  document.body.appendChild(el);
  await act(async () => createRoot(el).render(<App />));
  return el;
}

const cardCalls = () => invoke.mock.calls.filter(([cmd]) => cmd === "set_card_open");

// No meio da pílula (x 10 a 210), longe das pontas que redimensionam.
const pointer = (type: string, target: Element) =>
  target.dispatchEvent(new MouseEvent(type, { bubbles: true, button: 0, clientX: 110, clientY: 28 }));

describe("abrir e fechar o card (spec 003, história 2)", () => {
  it("passar o mouse na área transparente da janela ampliada fecha o card", async () => {
    const el = await render();
    await act(async () => pointer("pointerover", el.querySelector(".notch-hover")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => pointer("pointermove", frame));
    expect(cardCalls().at(-1)).toEqual(["set_card_open", expect.objectContaining({ open: false })]);
  });

  it("abre depois de o mouse parar na pílula e fecha ao sair da janela", async () => {
    const el = await render();
    const hover = el.querySelector(".notch-hover")!;
    await act(async () => pointer("pointerover", hover));
    expect(cardCalls()).toHaveLength(0);
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(cardCalls()).toEqual([["set_card_open", expect.objectContaining({ open: true })]]);
    await act(async () => pointer("pointerout", el.querySelector(".notch-frame")!));
    expect(cardCalls().at(-1)).toEqual(["set_card_open", expect.objectContaining({ open: false })]);
  });

  it("passar rápido não abre o card", async () => {
    const el = await render();
    await act(async () => pointer("pointerover", el.querySelector(".notch-hover")!));
    await act(async () => pointer("pointerout", el.querySelector(".notch-frame")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS * 2));
    expect(cardCalls()).toHaveLength(0);
  });

  it("apertar o botão antes do tempo cancela a abertura", async () => {
    const el = await render();
    const hover = el.querySelector(".notch-hover")!;
    await act(async () => pointer("pointerover", hover));
    await act(async () => pointer("pointerdown", el.querySelector(".notch")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS * 2));
    expect(cardCalls()).toHaveLength(0);
  });
});

describe("um card por IA (spec 005, FR-015)", () => {
  it("o card mostra o provedor do anel sob o mouse e troca sem fechar", async () => {
    invoke.mockImplementation((cmd: string, args?: { open?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(defaultState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      if (cmd === "set_card_open") return Promise.resolve(args?.open ? openState : defaultState);
      return Promise.resolve(null);
    });
    const el = await render();
    const title = () => el.querySelector(".usage-card__title")?.textContent;
    const codexPart = el.querySelector("[data-provider=codex] .ring")!;
    await act(async () => pointer("pointerover", codexPart));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(title()).toBe("Codex");
    expect(el.querySelectorAll(".usage-card__provider")).toHaveLength(1);
    const opened = cardCalls().length;
    await act(async () => pointer("pointerover", el.querySelector("[data-provider=claude] .ring")!));
    expect(title()).toBe("Claude");
    // Trocar de provedor não fecha o card: só mede de novo.
    expect(cardCalls().slice(opened).every(([, a]) => (a as { open: boolean }).open)).toBe(true);
  });
});
