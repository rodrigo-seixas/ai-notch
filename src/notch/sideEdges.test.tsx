// Spec 014: notch vertical nas bordas laterais.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { codexSnapshot, defaultState, hiddenState, okSnapshot } from "./fixtures";
import { ResizeSession, classifyPress } from "./pointer";
import { themeToCss } from "./themeToCss";
import { Notch } from "./Notch";
import type { NotchState } from "./types";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ hide: vi.fn(), startDragging: vi.fn(() => Promise.resolve()) }),
}));

const { default: App } = await import("../App");

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// Pílula em pé na lateral esquerda: 36 × 200, no meio de uma janela alta.
const leftState: NotchState = {
  ...defaultState,
  windowSize: { width: 342, height: 340 },
  pill: { x: 10, y: 70, width: 36, height: 200, radius: 18 },
  visibility: { ...defaultState.visibility, edge: "left" },
};
const rightState: NotchState = {
  ...leftState,
  pill: { ...leftState.pill, x: 296 },
  visibility: { ...leftState.visibility, edge: "right" },
};

async function renderApp(state: NotchState) {
  invoke.mockImplementation((cmd: string) => {
    if (cmd === "get_notch_state") return Promise.resolve(state);
    if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
    return Promise.resolve(null);
  });
  const el = document.createElement("div");
  document.body.appendChild(el);
  await act(async () => createRoot(el).render(<App />));
  return el;
}

beforeEach(() => invoke.mockReset());

describe("classes das laterais", () => {
  it("a Pílula na lateral fica em pé, com a classe do lado", async () => {
    const frame = (await renderApp(leftState)).querySelector(".notch-frame")!;
    expect([...frame.classList]).toEqual(
      expect.arrayContaining(["notch-frame--side", "notch-frame--left", "notch-frame--vertical"]),
    );
    const right = (await renderApp(rightState)).querySelector(".notch-frame")!;
    expect(right.classList.contains("notch-frame--right")).toBe(true);
    expect(right.classList.contains("notch-frame--bottom")).toBe(false);
  });

  it("o Cartão encosta na lateral sem girar (FR-003)", async () => {
    const card = { ...leftState, shape: "card" as const, pill: { x: 10, y: 120, width: 260, height: 100, radius: 12 } };
    const frame = (await renderApp(card)).querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--side")).toBe(true);
    expect(frame.classList.contains("notch-frame--vertical")).toBe(false);
  });

  it("no topo, nada de classe de lateral", async () => {
    const frame = (await renderApp({ ...defaultState, visibility: { ...defaultState.visibility, edge: "top" } }))
      .querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--side")).toBe(false);
    expect(frame.classList.contains("notch-frame--vertical")).toBe(false);
  });

  it("o modo escondido na lateral mostra o traço", async () => {
    const hidden = { ...hiddenState, ...leftState, visibility: { ...hiddenState.visibility, edge: "left" as const }, revealed: false };
    const el = await renderApp(hidden);
    expect(el.querySelector(".notch-strip")).not.toBeNull();
    expect(el.querySelector(".notch-frame")!.classList.contains("notch-frame--left")).toBe(true);
  });

  it("sem IA, o nome do app tem a classe que fica na vertical (FR-011)", () => {
    const el = document.createElement("div");
    act(() => createRoot(el).render(<Notch snapshots={[]} />));
    expect(el.querySelector(".notch__name")!.textContent).toBe("AI Notch");
  });
});

describe("redimensionar em pé (FR-006)", () => {
  const pill = leftState.pill;

  it("as pontas são as de cima e de baixo", () => {
    expect(classifyPress(28, pill, true, 72)).toBe("resize");
    expect(classifyPress(28, pill, true, 268)).toBe("resize");
    expect(classifyPress(28, pill, true, 170)).toBe("press");
    // Os lados da Pílula em pé não redimensionam.
    expect(classifyPress(11, pill, true, 170)).toBe("press");
    // Na horizontal, segue o x, como antes.
    expect(classifyPress(11, defaultState.pill)).toBe("resize");
  });

  it("a escala segue a distância vertical ao centro", () => {
    const calls: [number, boolean][] = [];
    const run: (() => void)[] = [];
    const session = new ResizeSession(
      { x: 28, y: 170 },
      { x: 28, y: 270 },
      100,
      1,
      (scale, commit) => calls.push([scale, commit]),
      (cb) => run.push(cb),
      () => undefined,
      "y",
    );
    // Mexer no x não muda nada; 50 px para baixo é 1,5×.
    session.move({ x: 200, y: 270 });
    expect(run).toHaveLength(0);
    session.move({ x: 28, y: 320 });
    session.end();
    expect(calls).toEqual([[1.5, true]]);
  });
});

describe("traço e efeitos na lateral (FR-007, FR-008)", () => {
  it("o traço fica em pé, centrado na altura da forma", () => {
    const vars = themeToCss({ ...leftState, visibility: { ...leftState.visibility, mode: "hover" } });
    expect(vars["--notch-strip-top"]).toBe("120px");
    expect(vars["--notch-strip-height"]).toBe("100px");
    // No topo, a altura não vale (o traço usa a espessura).
    const top = themeToCss({ ...defaultState, visibility: { ...defaultState.visibility, edge: "top" } });
    expect(top["--notch-strip-height"]).toBe("0px");
    expect(top["--notch-strip-width"]).toBe("100px");
  });

  it("em pé, o anel segue a largura da Pílula, não a altura (FR-002)", () => {
    expect(themeToCss(leftState)["--ring-size"]).toBe(themeToCss(defaultState)["--ring-size"]);
  });

  const css = readFileSync(resolve(__dirname, "notch.css"), "utf8");

  it("em pé, os anéis vão de cima para baixo e os textos ficam na vertical", () => {
    expect(css).toMatch(/\.notch-frame--vertical \.notch \{\s*flex-direction: column;/);
    expect(css).toMatch(/\.notch-frame--vertical \.notch__name,\s*\.notch-frame--vertical \.notch__status \{\s*writing-mode: vertical-rl;/);
    expect(css).toMatch(/\.notch-frame--vertical\.notch-frame--edge \.notch \{\s*cursor: ns-resize;/);
    // O percentual vai para baixo do anel.
    expect(css).toMatch(/\.notch-frame--vertical \.ring \{\s*flex-direction: column;/);
  });

  it("o traço encosta na lateral, com o lado da tela reto", () => {
    expect(css).toMatch(/\.notch-frame--side \.notch-strip \{[^}]*height: var\(--notch-strip-height\);[^}]*border-left: none;/);
    expect(css).toMatch(/\.notch-frame--right \.notch-strip \{[^}]*border-right: none;/);
  });

  it("Deslizar sai pela lateral e Zoom cresce a partir dela", () => {
    expect(css).toMatch(/\.notch-frame--slide\.notch-frame--left\.notch-frame--concealed \.notch \{\s*transform: translateX\(calc\(-1/);
    expect(css).toMatch(/\.notch-frame--slide\.notch-frame--right\.notch-frame--concealed \.notch \{\s*transform: translateX\(calc\(var\(--notch-width\)/);
    expect(css).toMatch(/\.notch-frame--zoom\.notch-frame--left \.notch \{\s*transform-origin: left center;/);
    expect(css).toMatch(/\.notch-frame--zoom\.notch-frame--right \.notch \{\s*transform-origin: right center;/);
  });
});
