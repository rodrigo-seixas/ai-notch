import { readFileSync } from "node:fs";
import { dissolveIntercept } from "./notch/dissolve";
import { resolve } from "node:path";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { codexSnapshot, defaultState, hiddenState, okSnapshot } from "./notch/fixtures";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
const { handlers } = vi.hoisted(() => ({ handlers: new Map<string, (event: { payload: unknown }) => void>() }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, run: (event: { payload: unknown }) => void) => {
    handlers.set(name, run);
    return Promise.resolve(() => undefined);
  },
}));
const { startDragging } = vi.hoisted(() => ({ startDragging: vi.fn(() => Promise.resolve()) }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ hide: vi.fn(), startDragging }),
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

describe("modo escondido (spec 004, história 1)", () => {
  const revealedState = { ...hiddenState, revealed: true };

  beforeEach(() => {
    invoke.mockImplementation((cmd: string, args?: { open?: boolean; revealed?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(hiddenState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve(args?.revealed ? revealedState : hiddenState);
      if (cmd === "set_card_open")
        return Promise.resolve(args?.open ? { ...revealedState, card: openState.card } : revealedState);
      return Promise.resolve(null);
    });
  });

  const revealCalls = () => invoke.mock.calls.filter(([cmd]) => cmd === "set_revealed");
  const frameOf = (el: HTMLElement) => el.querySelector(".notch-frame")!;

  it("só o traço aparece; parado nele, a região abre antes do efeito e o notch aparece", async () => {
    const el = await render();
    expect(el.querySelector(".notch-strip")).not.toBeNull();
    expect(frameOf(el).classList.contains("notch-frame--concealed")).toBe(true);
    await act(async () => pointer("pointermove", frameOf(el)));
    await act(async () => vi.advanceTimersByTime(149));
    expect(revealCalls()).toHaveLength(0);
    await act(async () => vi.advanceTimersByTime(1));
    expect(revealCalls()).toEqual([["set_revealed", { revealed: true }]]);
    expect(frameOf(el).getAttribute("data-phase")).toBe("showing");
    expect(frameOf(el).classList.contains("notch-frame--concealed")).toBe(false);
    await act(async () => vi.advanceTimersByTime(180));
    expect(frameOf(el).getAttribute("data-phase")).toBe("shown");
    expect(el.querySelector(".notch-strip")).toBeNull();
  });

  it("ao sair, fecha a região só depois do efeito de saída", async () => {
    const el = await render();
    await act(async () => pointer("pointermove", frameOf(el)));
    await act(async () => vi.advanceTimersByTime(150 + 180));
    await act(async () => pointer("pointerout", frameOf(el)));
    await act(async () => vi.advanceTimersByTime(600));
    expect(frameOf(el).getAttribute("data-phase")).toBe("hiding");
    expect(revealCalls()).toHaveLength(1);
    await act(async () => vi.advanceTimersByTime(180));
    expect(revealCalls().at(-1)).toEqual(["set_revealed", { revealed: false }]);
    expect(frameOf(el).getAttribute("data-phase")).toBe("hidden");
  });

  it("o traço não arrasta nem abre o card", async () => {
    startDragging.mockClear();
    const el = await render();
    await act(async () => pointer("pointerover", el.querySelector(".notch-hover")!));
    await act(async () => pointer("pointerdown", el.querySelector(".notch")!));
    await act(async () =>
      frameOf(el).dispatchEvent(
        new MouseEvent("pointermove", { bubbles: true, button: 0, clientX: 160, clientY: 28 }),
      ),
    );
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(cardCalls()).toHaveLength(0);
    expect(startDragging).not.toHaveBeenCalled();
  });

  it("com o notch chamado pelo traço, o card abre e segura o notch à mostra", async () => {
    const el = await render();
    await act(async () => pointer("pointermove", frameOf(el)));
    await act(async () => vi.advanceTimersByTime(150 + 180));
    await act(async () => pointer("pointermove", el.querySelector(".notch")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(cardCalls()).toEqual([["set_card_open", expect.objectContaining({ open: true })]]);
    await act(async () => vi.advanceTimersByTime(5000));
    expect(frameOf(el).getAttribute("data-phase")).toBe("shown");
  });

  it("com reduzir movimento, aparece sem duração de efeito (FR-014)", async () => {
    const original = window.matchMedia;
    window.matchMedia = ((query: string) => ({ matches: query.includes("reduce") })) as typeof window.matchMedia;
    try {
      const el = await render();
      expect(document.documentElement.style.getPropertyValue("--notch-reveal-duration")).toBe("0ms");
      await act(async () => pointer("pointermove", frameOf(el)));
      await act(async () => vi.advanceTimersByTime(150));
      await act(async () => vi.advanceTimersByTime(0));
      expect(frameOf(el).getAttribute("data-phase")).toBe("shown");
    } finally {
      window.matchMedia = original;
    }
  });
});

describe("modo escondido com toque (spec 004, revisão de QA)", () => {
  beforeEach(() => {
    const revealedState = { ...hiddenState, revealed: true };
    invoke.mockImplementation((cmd: string, args?: { revealed?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(hiddenState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve(args?.revealed ? revealedState : hiddenState);
      return Promise.resolve(null);
    });
  });

  const touch = (type: string, target: Element) => {
    const event = new MouseEvent(type, { bubbles: true, button: 0, clientX: 110, clientY: 12 });
    Object.defineProperty(event, "pointerType", { value: "touch" });
    target.dispatchEvent(event);
  };

  it("tocar no traço mostra o notch, que some 3 s depois do último toque", async () => {
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => touch("pointerdown", frame));
    await act(async () => touch("pointerup", frame));
    await act(async () => touch("pointerout", frame));
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    await act(async () => vi.advanceTimersByTime(2900));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    await act(async () => vi.advanceTimersByTime(100));
    await act(async () => vi.advanceTimersByTime(180));
    await act(async () => vi.advanceTimersByTime(1000));
    expect(frame.getAttribute("data-phase")).toBe("hidden");
  });
});

describe("borda de baixo (spec 004, história 2)", () => {
  it("o traço fica no pé da pílula", async () => {
    const bottom = { ...hiddenState, visibility: { ...hiddenState.visibility, edge: "bottom" as const } };
    invoke.mockImplementation((cmd: string) => {
      if (cmd === "get_notch_state") return Promise.resolve(bottom);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      return Promise.resolve(null);
    });
    const el = await render();
    expect(el.querySelector(".notch-frame")!.classList.contains("notch-frame--bottom")).toBe(true);
    expect(el.querySelector(".notch-strip")).not.toBeNull();
  });
});

describe("efeito e opacidade (spec 004, história 3)", () => {
  const withVisibility = (v: Partial<typeof defaultState.visibility>) => ({
    ...defaultState,
    visibility: { ...defaultState.visibility, ...v },
  });

  function serve(state: typeof defaultState) {
    invoke.mockImplementation((cmd: string, args?: { open?: boolean; revealed?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(state);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve({ ...state, revealed: !!args?.revealed });
      if (cmd === "set_card_open")
        return Promise.resolve(args?.open ? { ...state, card: openState.card } : state);
      return Promise.resolve(null);
    });
  }

  it("a opacidade em repouso vira a variável do notch; mouse em cima ou card aberto: 100%", async () => {
    serve(withVisibility({ restOpacity: 0.6 }));
    const el = await render();
    expect(document.documentElement.style.getPropertyValue("--notch-opacity")).toBe("0.6");
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--active")).toBe(false);
    await act(async () => pointer("pointerover", el.querySelector(".notch")!));
    expect(frame.classList.contains("notch-frame--active")).toBe(true);
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    await act(async () => pointer("pointerout", frame));
    expect(frame.classList.contains("notch-frame--active")).toBe(false);
  });

  it("Deslizar liga a classe do efeito, com a direção da borda", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "bottom", effect: "slide" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--slide")).toBe(true);
    expect(frame.classList.contains("notch-frame--bottom")).toBe(true);
  });

  it("card aberto (por exemplo, por toque) com o mouse fora: 100%", async () => {
    serve({ ...withVisibility({ restOpacity: 0.5 }), card: openState.card as typeof defaultState.card });
    const el = await render();
    expect(el.querySelector(".notch-frame")!.classList.contains("notch-frame--active")).toBe(true);
  });

  it("no modo escondido, 100% depois de aparecer com o mouse em cima, e só na pílula", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", restOpacity: 0.5 }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => pointer("pointermove", frame));
    expect(frame.classList.contains("notch-frame--active")).toBe(false);
    await act(async () => vi.advanceTimersByTime(150));
    await act(async () => vi.advanceTimersByTime(200));
    // Margem transparente: ainda em repouso.
    await act(async () => pointer("pointermove", frame));
    expect(frame.classList.contains("notch-frame--active")).toBe(false);
    await act(async () => pointer("pointermove", el.querySelector(".notch-hover")!));
    expect(frame.classList.contains("notch-frame--active")).toBe(true);
  });

  it("Deslizar no topo: classe do efeito sem a da base", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "slide" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--slide")).toBe(true);
    expect(frame.classList.contains("notch-frame--bottom")).toBe(false);
  });

  it("Zoom liga só a classe dele, na base e no topo (004b FR-012)", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "bottom", effect: "zoom" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--zoom")).toBe(true);
    expect(frame.classList.contains("notch-frame--slide")).toBe(false);
    expect(frame.classList.contains("notch-frame--bottom")).toBe(true);
  });

  it("Desfoque: a fase vai de escondido a aparecendo e a mostrado, com a classe do efeito", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "blur" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--blur")).toBe(true);
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    expect(document.documentElement.style.getPropertyValue("--notch-blur")).toBe("8px");
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    expect(frame.getAttribute("data-phase")).toBe("showing");
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.getAttribute("data-phase")).toBe("shown");
  });

  it("Dissolver: filtro de grãos só enquanto o efeito corre (spec 009, FR-002 e FR-006)", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "dissolve" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--dissolve")).toBe(true);
    expect(el.querySelector("filter#notch-dissolve feTurbulence")).not.toBeNull();
    // Escondido desde o começo: não anima nada ao abrir.
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    expect(frame.getAttribute("data-phase")).toBe("showing");
    expect(frame.hasAttribute("data-dissolving")).toBe(true);
    const func = el.querySelector("feFuncA")!;
    await act(async () => vi.advanceTimersByTime(160));
    const middle = Number(func.getAttribute("intercept"));
    expect(middle).toBeLessThan(dissolveIntercept(1));
    expect(middle).toBeGreaterThan(dissolveIntercept(0));
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
    expect(Number(func.getAttribute("intercept"))).toBe(dissolveIntercept(1));
  });

  async function shownDissolve(extra: Partial<typeof defaultState> = {}) {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "dissolve" }), revealed: false, ...extra });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    return { el, frame, func: () => Number(el.querySelector("feFuncA")!.getAttribute("intercept")) };
  }

  it("Dissolver: some em grãos até não sobrar nada, e escondido não é pintado (cenário 3)", async () => {
    const { frame, func } = await shownDissolve();
    await act(async () => pointer("pointerout", frame));
    await act(async () => vi.advanceTimersByTime(600));
    expect(frame.getAttribute("data-phase")).toBe("hiding");
    expect(frame.hasAttribute("data-dissolving")).toBe(true);
    await act(async () => vi.advanceTimersByTime(90));
    expect(func()).toBeLessThan(dissolveIntercept(1));
    expect(func()).toBeGreaterThan(dissolveIntercept(0));
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    expect(frame.classList.contains("notch-frame--concealed")).toBe(true);
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
    expect(func()).toBe(dissolveIntercept(0));
    // Parado, sem laço de quadros (FR-006).
    expect(vi.getTimerCount()).toBe(0);
  });

  it("Dissolver: o mouse que volta no meio do sumiço continua do ponto em que estava (cenário 4)", async () => {
    const { el, frame, func } = await shownDissolve();
    await act(async () => pointer("pointerout", frame));
    await act(async () => vi.advanceTimersByTime(600));
    await act(async () => vi.advanceTimersByTime(90));
    const middle = func();
    expect(middle).toBeLessThan(dissolveIntercept(1));
    await act(async () => pointer("pointermove", el.querySelector(".notch")!));
    expect(frame.hasAttribute("data-dissolving")).toBe(true);
    // Logo depois da volta, o limiar parte do meio, não do fim.
    expect(Math.abs(func() - middle)).toBeLessThan(1);
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
    expect(func()).toBe(dissolveIntercept(1));
  });

  it("Dissolver com reduzir movimento: aparece e some na hora, sem grãos (cenário 6)", async () => {
    const original = window.matchMedia;
    window.matchMedia = ((query: string) => ({ matches: query.includes("reduce") })) as typeof window.matchMedia;
    try {
      serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "dissolve" }), revealed: false });
      const el = await render();
      const frame = el.querySelector(".notch-frame")!;
      await act(async () => pointer("pointermove", frame));
      await act(async () => vi.advanceTimersByTime(150));
      expect(frame.hasAttribute("data-dissolving")).toBe(false);
      expect(Number(el.querySelector("feFuncA")!.getAttribute("intercept"))).toBe(dissolveIntercept(1));
    } finally {
      window.matchMedia = original;
    }
  });

  it("trocar para Fade no meio do Dissolver para o efeito e o laço", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "dissolve" }), revealed: false });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150 + 50));
    expect(frame.hasAttribute("data-dissolving")).toBe(true);
    const fade = { ...withVisibility({ mode: "hover", edge: "top", effect: "fade" }), revealed: true };
    await act(async () => handlers.get("notch://state-changed")!({ payload: fade }));
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
    expect(frame.classList.contains("notch-frame--dissolve")).toBe(false);
    expect(el.querySelector("#notch-dissolve")).toBeNull();
    await act(async () => vi.advanceTimersByTime(400));
    expect(frame.getAttribute("data-phase")).toBe("shown");
  });

  it("Dissolver com a região já aberta ao recarregar: não anima ao abrir", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "dissolve" }), revealed: true });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    expect(frame.hasAttribute("data-dissolving")).toBe(false);
  });

  it("o card não fica sob o filtro do Dissolver", () => {
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8");
    const rule = css.match(/([^{}]+)\{\s*filter: url\(#notch-dissolve\);/)!;
    expect(rule[1].trim()).toBe(".notch-frame--dissolve[data-dissolving] .notch");
  });

  it("outro efeito não desenha o filtro do Dissolver", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "fade" }), revealed: false });
    const el = await render();
    expect(el.querySelector("#notch-dissolve")).toBeNull();
    expect(el.querySelector(".notch-frame")!.classList.contains("notch-frame--dissolve")).toBe(false);
  });

  it("CSS do Dissolver: opacidade mantida, filtro só animando, escondido sem pintura e sem filtro com reduzir movimento", () => {
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8").replace(
      /\/\*[\s\S]*?\*\//g,
      "",
    );
    const [main, reduced] = css.split("@media (prefers-reduced-motion: reduce)");
    expect(main).toMatch(/\.notch-frame--dissolve\.notch-frame--concealed \.notch \{\s*opacity: var\(--notch-opacity\);/);
    expect(main).toMatch(/\.notch-frame--dissolve\[data-dissolving\] \.notch \{\s*filter: url\(#notch-dissolve\);/);
    expect(main).toMatch(
      /\.notch-frame--dissolve\.notch-frame--concealed:not\(\[data-dissolving\]\) \.notch \{\s*visibility: hidden;/,
    );
    for (const rule of main.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
      const [, selector, body] = rule;
      if (/\bfilter:/.test(body) && /--dissolve/.test(selector)) expect(selector).toMatch(/data-dissolving/);
    }
    expect(reduced).toMatch(/\.notch-frame--dissolve\[data-dissolving\] \.notch \{\s*filter: none;/);
  });

  it("CSS do Zoom e do Desfoque: só escondido, a partir da borda e sem animar com reduzir movimento (004b FR-013 a FR-015)", () => {
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8").replace(
      /\/\*[\s\S]*?\*\//g,
      "",
    );
    const [main, reduced] = css.split("@media (prefers-reduced-motion: reduce)");
    // Origem do Zoom no centro da borda do traço.
    expect(main).toMatch(/\.notch-frame--zoom \.notch \{\s*transform-origin: center top;/);
    expect(main).toMatch(/\.notch-frame--zoom\.notch-frame--bottom \.notch \{\s*transform-origin: center bottom;/);
    // Visível nítido e no lugar: escala e filtro só valem escondido (FR-015).
    for (const rule of main.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
      const [, selector, body] = rule;
      if (/\b(transform|filter):/.test(body) && /--zoom|--blur/.test(selector)) {
        expect(selector).toMatch(/--concealed/);
      }
    }
    expect(main).toMatch(/\.notch-frame--zoom\.notch-frame--concealed \.notch \{\s*transform: scale\(0\.6\);/);
    expect(main).toMatch(/\.notch-frame--blur\.notch-frame--concealed \.notch \{\s*filter: blur\(var\(--notch-blur\)\);/);
    // Escondido, o notch do Desfoque não é pintado (research.md R6).
    expect(main).toMatch(
      /\.notch-frame--blur\[data-phase="hidden"\] \.notch,\s*\.notch-frame--blur\[data-phase="arming"\] \.notch \{\s*visibility: hidden;/,
    );
    // Reduzir movimento: sem transição, sem escala e sem filtro (FR-014).
    expect(reduced).toMatch(/\.notch \{\s*transition: none;/);
    expect(reduced).toMatch(/\.notch-frame--zoom\.notch-frame--concealed \.notch \{\s*transform: none;/);
    expect(reduced).toMatch(/\.notch-frame--blur\.notch-frame--concealed \.notch \{\s*filter: none;/);
  });

  it("Nenhum: aparece sem duração de efeito", async () => {
    serve({ ...withVisibility({ mode: "hover", edge: "top", effect: "none" }), revealed: false });
    const el = await render();
    expect(document.documentElement.style.getPropertyValue("--notch-reveal-duration")).toBe("0ms");
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    await act(async () => vi.advanceTimersByTime(0));
    expect(frame.getAttribute("data-phase")).toBe("shown");
  });
});

describe("traço e Fade (spec 004b, história 1)", () => {
  it("o traço usa a largura e a borda do tema; o Fade é transição contínua (FR-005)", async () => {
    const hidden = {
      ...defaultState,
      visibility: { ...defaultState.visibility, mode: "hover" as const, edge: "top" as const },
      revealed: false,
    };
    invoke.mockImplementation((cmd: string, args?: { revealed?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(hidden);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve({ ...hidden, revealed: !!args?.revealed });
      return Promise.resolve(null);
    });
    const el = await render();
    const root = document.documentElement.style;
    expect(root.getPropertyValue("--notch-strip-width")).toBe("100px");
    expect(root.getPropertyValue("--notch-strip-border")).toBe("#FFFFFF66");
    const frame = el.querySelector(".notch-frame")!;
    const notch = el.querySelector(".notch")!;
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    await act(async () => vi.advanceTimersByTime(0));
    expect(frame.classList.contains("notch-frame--concealed")).toBe(false);
    // Sai e volta no meio do sumiço: o mesmo elemento só troca de classe,
    // então a transição em CSS continua do ponto onde estava.
    await act(async () => pointer("pointerout", frame));
    await act(async () => vi.advanceTimersByTime(600));
    await act(async () => pointer("pointermove", el.querySelector(".notch-hover")!));
    expect(el.querySelector(".notch")).toBe(notch);
    // A folha não usa @keyframes no notch, que recomeçariam do zero.
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8");
    expect(css).not.toMatch(/@keyframes/);
    // Lado encostado na borda da tela: reto e sem destaque (topo e base).
    expect(css).toMatch(/\.notch-strip \{[^}]*border-top: none;[^}]*border-radius: 0 0 var/);
    expect(css).toMatch(/\.notch-frame--bottom \.notch-strip \{[^}]*border-bottom: none;[^}]*border-radius: var\(--notch-strip-radius\) var\(--notch-strip-radius\) 0 0/);
    expect(css).toContain("--notch-reveal-curve: cubic-bezier(0.4, 0, 0.2, 1)");
  });
});

describe("atalho de teclado no notch (spec 004b, história 2)", () => {
  const hidden = {
    ...defaultState,
    visibility: { ...defaultState.visibility, mode: "hover" as const, edge: "top" as const },
    revealed: false,
  };
  function serve() {
    invoke.mockImplementation((cmd: string, args?: { revealed?: boolean; open?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(hidden);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve({ ...hidden, revealed: !!args?.revealed });
      if (cmd === "set_card_open")
        return Promise.resolve(
          args?.open ? { ...hidden, revealed: true, card: openState.card as typeof defaultState.card } : { ...hidden, revealed: true },
        );
      return Promise.resolve(null);
    });
  }
  const shortcut = () => handlers.get("notch://shortcut")!({ payload: null });

  it("mostra sem o mouse e fica; de novo, volta ao traço", async () => {
    serve();
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => shortcut());
    await act(async () => vi.advanceTimersByTime(0));
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    await act(async () => vi.advanceTimersByTime(5000));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    await act(async () => shortcut());
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("hidden");
  });

  it("notch fechado pela bandeja: o estado volta ao traço e o atalho mostra inteiro", async () => {
    serve();
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    await act(async () => shortcut());
    await act(async () => vi.advanceTimersByTime(0));
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    // ShowAndReveal no Rust: primeiro o estado (revealed false), depois o atalho.
    await act(async () => handlers.get("notch://state-changed")!({ payload: hidden }));
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    await act(async () => shortcut());
    await act(async () => vi.advanceTimersByTime(0));
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("shown");
  });

  it("com o card aberto, esconder pelo atalho fecha o card", async () => {
    serve();
    const el = await render();
    await act(async () => shortcut());
    await act(async () => vi.advanceTimersByTime(0));
    await act(async () => vi.advanceTimersByTime(180));
    await act(async () => pointer("pointerover", el.querySelector(".notch-hover")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(invoke).toHaveBeenCalledWith("set_card_open", expect.objectContaining({ open: true }));
    invoke.mockClear();
    await act(async () => shortcut());
    expect(invoke).toHaveBeenCalledWith("set_card_open", expect.objectContaining({ open: false }));
  });
});

describe("formas (spec 006)", () => {
  const cardState = { ...defaultState, shape: "card" as const, rows: 2 };

  // Nas três formas, no modo escondido (FR-008): o traço centrado na forma,
  // o efeito escolhido e o card abrindo por cima da forma revelada.
  const shapes = ["pill", "card", "drop", "punch", "split", "liquid"] as const;
  const effects = ["fade", "slide", "zoom", "blur", "dissolve"] as const;
  const shapeCases = shapes.flatMap((shape) => effects.map((effect) => ({ shape, effect })));

  it.each(shapeCases)("$shape com $effect: traço centrado, aparece e abre o card", async ({ shape, effect }) => {
    const pill = shape === "drop" ? { x: 10, y: 10, width: 116, height: 40, radius: 0 } : defaultState.pill;
    const hidden = {
      ...hiddenState,
      shape,
      pill,
      visibility: { ...hiddenState.visibility, effect },
    };
    invoke.mockImplementation((cmd: string, args?: { open?: boolean; revealed?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(hidden);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      if (cmd === "set_revealed") return Promise.resolve({ ...hidden, revealed: !!args?.revealed });
      if (cmd === "set_card_open")
        return Promise.resolve(
          args?.open
            ? { ...hidden, revealed: true, card: openState.card as typeof defaultState.card }
            : { ...hidden, revealed: true },
        );
      return Promise.resolve(null);
    });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains(`notch-frame--shape-${shape}`)).toBe(true);
    expect(frame.classList.contains("notch-frame--concealed")).toBe(true);
    expect(el.querySelector(".notch-strip")).not.toBeNull();
    const style = document.documentElement.style;
    const left = parseFloat(style.getPropertyValue("--notch-strip-left"));
    const width = parseFloat(style.getPropertyValue("--notch-strip-width"));
    expect(left + width / 2).toBeCloseTo(pill.x + pill.width / 2, 1);
    await act(async () => pointer("pointermove", frame));
    await act(async () => vi.advanceTimersByTime(150));
    await act(async () => vi.advanceTimersByTime(180));
    expect(frame.getAttribute("data-phase")).toBe("shown");
    expect(frame.classList.contains(`notch-frame--shape-${shape}`)).toBe(true);
    expect(el.querySelector(shape === "pill" ? ".notch" : `.notch--${shape}`)).not.toBeNull();
    if (shape === "drop") expect(el.querySelector(".notch__drop")).not.toBeNull();
    await act(async () => pointer("pointerover", el.querySelector("[data-provider=claude]")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(cardCalls()).toContainEqual(["set_card_open", expect.objectContaining({ open: true })]);
  });

  it.each(["punch", "split", "liquid"] as const)(
    "%s: o mouse na segunda parte abre o card daquela IA (spec 010, cenário 1.6)",
    async (shape) => {
      const state = { ...defaultState, shape, rows: 2, pill: { x: 10, y: 10, width: 220, height: 44, radius: 22 } };
      invoke.mockImplementation((cmd: string, args?: { open?: boolean }) => {
        if (cmd === "get_notch_state") return Promise.resolve(state);
        if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
        if (cmd === "set_card_open")
          return Promise.resolve(args?.open ? { ...state, card: openState.card as typeof defaultState.card } : state);
        return Promise.resolve(null);
      });
      const el = await render();
      const parts = el.querySelectorAll(".notch__part");
      expect([...parts].map((p) => p.getAttribute("data-provider"))).toEqual(["claude", "codex"]);
      await act(async () => pointer("pointerover", el.querySelector("[data-provider=codex] .ring")!));
      await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
      expect(cardCalls()).toContainEqual(["set_card_open", expect.objectContaining({ open: true })]);
      expect(el.querySelector(".usage-card__title")!.textContent).toBe("Codex");
    },
  );

  it("trocar de forma no modo escondido mantém o notch escondido", async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === "get_notch_state") return Promise.resolve(hiddenState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot]);
      return Promise.resolve(null);
    });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    await act(async () =>
      handlers.get("notch://state-changed")!({
        payload: { ...hiddenState, shape: "drop", pill: { x: 10, y: 10, width: 116, height: 40, radius: 0 } },
      }),
    );
    expect(frame.classList.contains("notch-frame--shape-drop")).toBe(true);
    expect(frame.getAttribute("data-phase")).toBe("hidden");
    expect(frame.classList.contains("notch-frame--concealed")).toBe(true);
    expect(el.querySelector(".notch-strip")).not.toBeNull();
  });

  it("Gota: fundo com a cor do tema, borda aberta do lado da tela e sombra do tema", async () => {
    const dropState = { ...defaultState, shape: "drop" as const, pill: { x: 10, y: 10, width: 116, height: 40, radius: 0 } };
    invoke.mockImplementation((cmd: string) => {
      if (cmd === "get_notch_state") return Promise.resolve(dropState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      return Promise.resolve(null);
    });
    const el = await render();
    const paths = el.querySelectorAll(".notch__drop path");
    expect(paths).toHaveLength(2);
    expect(paths[0].getAttribute("d")).toMatch(/Z$/);
    expect(paths[1].getAttribute("d")).not.toMatch(/Z/);
    expect(document.documentElement.style.getPropertyValue("--notch-drop-shoulder")).toBe("10px");
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8");
    expect(css).toMatch(/\.notch__drop-fill \{\s*fill: var\(--notch-bg\);/);
    expect(css).toMatch(/\.notch__drop \{[^}]*filter: var\(--notch-drop-shadow\);/);
  });

  it("o quadro leva a classe da forma e o Cartão desenha uma linha por IA", async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === "get_notch_state") return Promise.resolve(cardState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      return Promise.resolve(null);
    });
    const el = await render();
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--shape-card")).toBe(true);
    expect(el.querySelectorAll(".notch--card .notch__row")).toHaveLength(2);
    expect(document.documentElement.style.getPropertyValue("--notch-card-row-height")).toBe("34px");
  });

  it("CSS do Cartão: a linha da IA continua em linha, e o reinício usa a cor do texto", () => {
    const css = readFileSync(resolve(process.cwd(), "src/notch/notch.css"), "utf8").replace(
      /\/\*[\s\S]*?\*\//g,
      "",
    );
    expect(css).toMatch(/\.notch__row\.notch__provider \{\s*display: flex;/);
    expect(css).toMatch(/\.notch--card \{[^}]*flex-direction: column;/);
    expect(css).toMatch(/\.notch__row \{[^}]*height: var\(--notch-card-row-height\);/);
    expect(css).toMatch(/\.notch__row-reset \{[^}]*color: var\(--notch-fg\);/);
  });

  it("estado novo com outra forma e o card aberto: o card fecha e reabre na próxima passada", async () => {
    invoke.mockImplementation((cmd: string, args?: { open?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(defaultState);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      if (cmd === "set_card_open")
        return Promise.resolve(args?.open ? { ...openState } : defaultState);
      return Promise.resolve(null);
    });
    const el = await render();
    await act(async () => pointer("pointerover", el.querySelector(".notch-hover")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(el.querySelector(".usage-card:not(.usage-card--measuring)")).not.toBeNull();
    // O Rust troca a forma e fecha o card (set_shape).
    await act(async () => handlers.get("notch://state-changed")!({ payload: cardState }));
    const frame = el.querySelector(".notch-frame")!;
    expect(frame.classList.contains("notch-frame--shape-card")).toBe(true);
    expect(frame.classList.contains("notch-frame--shape-pill")).toBe(false);
    expect(el.querySelector(".usage-card:not(.usage-card--measuring)")).toBeNull();
    invoke.mockClear();
    await act(async () => pointer("pointerout", frame));
    await act(async () => pointer("pointerover", el.querySelector(".notch__row")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(cardCalls()).toEqual([["set_card_open", expect.objectContaining({ open: true })]]);
  });
});


describe("anel da semana (spec 013)", () => {
  it("pontilhado escolhido em Aparência vira a classe do quadro, com os dois anéis", async () => {
    const claude = { ...okSnapshot, outerRing: { label: "Semana", percent: 12, expired: false } };
    for (const weekRing of ["solid", "dotted"] as const) {
      invoke.mockImplementation((cmd: string) => {
        if (cmd === "get_notch_state") return Promise.resolve({ ...defaultState, weekRing });
        if (cmd === "get_provider_snapshots") return Promise.resolve([claude]);
        return Promise.resolve(null);
      });
      const el = await render();
      const frame = el.querySelector(".notch-frame")!;
      expect(frame.classList.contains("notch-frame--week-dotted")).toBe(weekRing === "dotted");
      expect(el.querySelector('[data-ring="week"]')).not.toBeNull();
    }
  });
});

describe("spec 016: IAs escolhidas e formas em pé", () => {
  const withSnapshots = (state: typeof defaultState) =>
    invoke.mockImplementation((cmd: string, args?: { open?: boolean }) => {
      if (cmd === "get_notch_state") return Promise.resolve(state);
      if (cmd === "get_provider_snapshots") return Promise.resolve([okSnapshot, codexSnapshot]);
      if (cmd === "set_card_open") return Promise.resolve(args?.open ? { ...state, card: openState.card } : state);
      return Promise.resolve(null);
    });

  it("IA desligada não aparece no notch nem no card de detalhes", async () => {
    withSnapshots({ ...defaultState, providers: ["codex"] });
    const el = await render();
    expect([...el.querySelectorAll(".notch [data-provider]")].map((e) => e.getAttribute("data-provider"))).toEqual(["codex"]);
    await act(async () => pointer("pointerover", el.querySelector(".notch")!));
    await act(async () => vi.advanceTimersByTime(CARD_DELAY_MS));
    expect(el.querySelector(".usage-card__title")?.textContent).toBe("Codex");
  });

  it("na lateral esquerda, o Líquido empilha as partes pela altura da forma", async () => {
    const pill = { x: 10, y: 10, width: 43, height: 198, radius: 21 };
    withSnapshots({ ...defaultState, shape: "liquid", rows: 2, pill, visibility: { ...defaultState.visibility, edge: "left" } });
    const el = await render();
    expect(el.querySelector(".notch-frame")!.classList.contains("notch-frame--vertical")).toBe(true);
    const parts = [...el.querySelectorAll<HTMLElement>(".notch__part")];
    expect(parts).toHaveLength(2);
    expect(parts[0].style.top).toBe("0px");
    expect(parseFloat(parts[1].style.top)).toBeGreaterThan(90);
    expect(parts[0].style.width).toBe("100%");
  });
});
