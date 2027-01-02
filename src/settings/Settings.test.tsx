import { describe, expect, it, vi } from "vitest";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { Settings, type SettingsApi } from "./Settings";
import { PREVIEW_PAUSE_MS } from "./Preview";
import { defaultState, okSnapshot } from "../notch/fixtures";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { SettingsView } from "./types";

// @ts-expect-error flag do React para act() fora de um runner de testes do React
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const base: SettingsView = {
  version: "0.2.0",
  visible: true,
  scalePercent: 100,
  scale: 1.15,
  defaultScale: 1.15,
  canGrow: true,
  canShrink: true,
  isDefaultSize: true,
  autostart: true,
  autoUpdate: true,
  hideInFullscreen: true,
  warnings: [],
  update: null,
  providers: [],
  notchProviders: [
    { id: "claude", shown: true },
    { id: "codex", shown: true },
    { id: "grok", shown: true },
  ],
  preview: null,
  appearance: {
    mode: "always",
    edge: "free",
    effect: "fade",
    restOpacityPercent: 100,
    lowContrast: false,
    shortcut: null,
    shortcutError: null,
    shape: "pill",
    shapes: [
      { id: "pill", name: "Pílula" },
      { id: "card", name: "Cartão" },
    ],
    shapeHint: false,
    weekRing: "solid",
  },
};

function fakeApi(view: SettingsView = base) {
  let listener: ((v: SettingsView) => void) | null = null;
  const api: SettingsApi = {
    load: vi.fn(async () => view),
    setVisible: vi.fn(async (visible: boolean) => ({ ...view, visible })),
    changeSize: vi.fn(async () => ({ ...view, scalePercent: 125, isDefaultSize: false })),
    setAutostart: vi.fn(async (autostart: boolean) => ({ ...view, autostart })),
    setAutoUpdate: vi.fn(async (autoUpdate: boolean) => ({ ...view, autoUpdate })),
    setHideInFullscreen: vi.fn(async (hideInFullscreen: boolean) => ({ ...view, hideInFullscreen })),
    setScaleExact: vi.fn(async (scale: number) => ({ ...view, scale })),
    setNotchProviders: vi.fn(async (notchProviders: SettingsView["notchProviders"]) => ({ ...view, notchProviders })),
    openPolicyLink: vi.fn(async () => {}),
    closeWindow: vi.fn(async () => {}),
    onCloseRequested: vi.fn(() => () => {}),
    installUpdate: vi.fn(async () => view),
    setVisibilityMode: vi.fn(async (mode: "always" | "hover") => ({
      ...view,
      appearance: { ...view.appearance, mode },
    })),
    setEffect: vi.fn(async (effect: "none" | "fade" | "slide" | "zoom" | "blur" | "dissolve") => ({
      ...view,
      appearance: { ...view.appearance, effect },
    })),
    setRestOpacity: vi.fn(async (percent: number) => ({
      ...view,
      appearance: { ...view.appearance, restOpacityPercent: percent, lowContrast: percent < 60 },
    })),
    setShortcut: vi.fn(async (shortcut: string) =>
      shortcut === "Ctrl+Shift+M"
        ? { ...view, appearance: { ...view.appearance, shortcutError: "refused" as const } }
        : { ...view, appearance: { ...view.appearance, shortcut, shortcutError: null } },
    ),
    setShape: vi.fn(async (shape: "pill" | "card" | "drop") => ({
      ...view,
      appearance: { ...view.appearance, shape },
    })),
    setWeekRing: vi.fn(async (weekRing: "solid" | "dotted") => ({
      ...view,
      appearance: { ...view.appearance, weekRing },
    })),
    clearShortcut: vi.fn(async () => ({ ...view, appearance: { ...view.appearance, shortcut: null } })),
    onChanged: (apply) => {
      listener = apply;
      return () => (listener = null);
    },
  };
  return { api, push: (v: SettingsView) => listener?.(v) };
}

async function render(api: SettingsApi) {
  const el = document.createElement("div");
  document.body.appendChild(el);
  await act(async () => createRoot(el).render(<Settings api={api} />));
  return el;
}

/** Esc: desfaz e fecha, como o Cancelar de antes (spec 015, FR-007). */
const pressEsc = () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));

const button = (el: HTMLElement, text: string) =>
  [...el.querySelectorAll("button")].find(
    (b) => b.textContent === text || b.getAttribute("aria-label") === text,
  )!;

/** Escolhe a seção no menu lateral (spec 008). */
async function openTab(el: HTMLElement, label: string) {
  const tab = [...el.querySelectorAll<HTMLButtonElement>('[role="tab"]')].find((t) => t.textContent === label)!;
  await act(async () => tab.click());
}

describe("tela de Configurações", () => {
  it("seção Aparência: escolhe o modo escondido e mostra a escolha salva (spec 004)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const radios = [...el.querySelectorAll<HTMLInputElement>('input[name="visibility-mode"]')];
    expect(radios.map((r) => r.parentElement!.textContent)).toEqual([
      "Sempre visível",
      "Ao passar o mouse",
    ]);
    expect(radios[0].checked).toBe(true);
    const group = radios[0].closest('[role="radiogroup"]')!;
    expect(el.querySelector(`#${group.getAttribute("aria-labelledby")}`)!.textContent).toBe("Modo de exibição");
    await act(async () => radios[1].click());
    expect(api.setVisibilityMode).toHaveBeenCalledWith("hover");
    expect(radios[1].checked).toBe(true);
  });

  it("forma: as opções na ordem do Rust, salva pelo Rust e escolhida pelo teclado (spec 006, FR-002)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const radios = [...el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')];
    expect(radios.map((r) => r.parentElement!.textContent)).toEqual(["Pílula", "Cartão"]);
    expect(radios[0].closest("fieldset")!.querySelector("legend")!.textContent).toBe("Forma do notch");
    expect(radios[0].checked).toBe(true);
    await openTab(el, "Aparência");
    // Grupo de rádio nativo: as setas e o Tab funcionam sem código próprio.
    expect(radios.every((r) => r.type === "radio" && r.name === "notch-shape")).toBe(true);
    radios[1].focus();
    expect(document.activeElement).toBe(radios[1]);
    await act(async () => radios[1].click());
    expect(api.setShape).toHaveBeenCalledWith("card");
    expect(radios[1].checked).toBe(true);
    expect(el.querySelector("#shape-hint")!.textContent).toBe("");
  });

  it("forma: aviso da Gota com o notch solto (spec 006, história 1)", async () => {
    const { api } = fakeApi({
      ...base,
      appearance: {
        ...base.appearance,
        shape: "drop",
        shapes: [...base.appearance.shapes, { id: "drop", name: "Gota" }],
        shapeHint: true,
      },
    });
    const el = await render(api);
    const hint = el.querySelector("#shape-hint")!;
    expect(hint.getAttribute("role")).toBe("status");
    expect(hint.textContent).toBe("A gota aparece quando o notch encosta numa borda da tela.");
  });

  it("efeito: Nenhum, Fade, Deslizar, Zoom, Desfoque ou Dissolver, salvo pelo Rust (FR-013, 004b FR-012, 009 FR-001)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const radios = [...el.querySelectorAll<HTMLInputElement>('input[name="reveal-effect"]')];
    expect(radios.map((r) => r.parentElement!.textContent)).toEqual([
      "Nenhum",
      "Fade",
      "Deslizar",
      "Zoom",
      "Desfoque",
      "Dissolver",
    ]);
    expect(radios[1].checked).toBe(true);
    await act(async () => radios[2].click());
    expect(api.setEffect).toHaveBeenCalledWith("slide");
    expect(radios[2].checked).toBe(true);
    await act(async () => radios[3].click());
    expect(api.setEffect).toHaveBeenCalledWith("zoom");
    await act(async () => radios[4].click());
    expect(api.setEffect).toHaveBeenCalledWith("blur");
    expect(radios[4].checked).toBe(true);
    await act(async () => radios[5].click());
    expect(api.setEffect).toHaveBeenCalledWith("dissolve");
    expect(radios[5].checked).toBe(true);
  });

  it("opacidade em repouso de 30% a 100% em passos de 10%, com aviso de contraste (FR-015, FR-017)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const range = el.querySelector<HTMLInputElement>("#rest-opacity")!;
    expect([range.min, range.max, range.step]).toEqual(["30", "100", "10"]);
    expect(range.getAttribute("aria-valuetext")).toBe("100%");
    expect(el.querySelector('output[for="rest-opacity"]')!.textContent).toBe("100%");
    // O aviso fica montado e vazio, para o leitor de tela anunciar o texto.
    expect(el.querySelector("#rest-opacity-warning")!.textContent).toBe("");
    expect(range.hasAttribute("aria-describedby")).toBe(false);
    await act(async () => {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
      setter.call(range, "30");
      range.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(api.setRestOpacity).toHaveBeenCalledWith(30);
    expect(range.getAttribute("aria-valuetext")).toBe("30%");
    const warning = el.querySelector("#rest-opacity-warning")!;
    expect(warning.textContent).toBe("Com essa opacidade, o consumo pode ficar difícil de ler.");
    expect(range.getAttribute("aria-describedby")).toBe("rest-opacity-warning");
  });

  it("opacidade pelo teclado: passos rápidos não se perdem e a resposta antiga é descartada", async () => {
    const { api } = fakeApi();
    const answers: Array<(v: SettingsView) => void> = [];
    api.setRestOpacity = vi.fn(
      (percent: number) =>
        new Promise<SettingsView>((resolve) =>
          answers.push(() =>
            resolve({ ...base, appearance: { ...base.appearance, restOpacityPercent: percent } }),
          ),
        ),
    );
    const el = await render(api);
    const range = el.querySelector<HTMLInputElement>("#rest-opacity")!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    for (const value of ["90", "80"]) {
      await act(async () => {
        setter.call(range, value);
        range.dispatchEvent(new Event("input", { bubbles: true }));
      });
    }
    // O controle já mostra o último passo antes de o Rust responder.
    expect(range.value).toBe("80");
    await act(async () => answers[1]({} as SettingsView));
    await act(async () => answers[0]({} as SettingsView));
    expect(range.value).toBe("80");
    expect(el.querySelector('output[for="rest-opacity"]')!.textContent).toBe("80%");
  });

  it("controles da Aparência são nativos e alcançáveis pelo teclado", async () => {
    const el = await render(fakeApi().api);
    await openTab(el, "Aparência");
    // Rádios do mesmo grupo: Tab entra no grupo e as setas trocam a opção.
    const effects = [...el.querySelectorAll<HTMLInputElement>('input[name="reveal-effect"]')];
    expect(effects.every((r) => r.type === "radio" && r.tabIndex !== -1)).toBe(true);
    expect(effects[0].closest("fieldset")!.querySelector("legend")!.textContent).toBe(
      "Ao aparecer e sumir",
    );
    const range = el.querySelector<HTMLInputElement>("#rest-opacity")!;
    expect(range.type).toBe("range");
    expect(range.tabIndex).not.toBe(-1);
    range.focus();
    expect(document.activeElement).toBe(range);
  });

  it("abre já com o modo escondido quando ele foi salvo (FR-018)", async () => {
    const el = await render(fakeApi({ ...base, appearance: { ...base.appearance, mode: "hover", edge: "top" } }).api);
    const radios = [...el.querySelectorAll<HTMLInputElement>('input[name="visibility-mode"]')];
    expect(radios[1].checked).toBe(true);
  });

  it("mostra versão, tamanho e as opções do estado", async () => {
    const el = await render(fakeApi().api);
    expect(el.textContent).toContain("AI Notch v0.2.0");
    expect(el.querySelector('output[for="notch-size"]')!.textContent).toBe("100%");
    expect(el.textContent).toContain("Você está na versão mais recente.");
    expect(button(el, "Tamanho padrão").disabled).toBe(true);
  });

  it("os botões de tamanho chamam o Rust e mostram o novo valor", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => button(el, "Aumentar o notch").click());
    expect(api.changeSize).toHaveBeenCalledWith(1);
    expect(el.querySelector('output[for="notch-size"]')!.textContent).toBe("125%");
    await act(async () => button(el, "Tamanho padrão").click());
    expect(api.changeSize).toHaveBeenCalledWith(0);
  });

  it("limites desabilitam aumentar e diminuir", async () => {
    const el = await render(fakeApi({ ...base, canGrow: false, canShrink: false }).api);
    expect(button(el, "Aumentar o notch").disabled).toBe(true);
    expect(button(el, "Diminuir o notch").disabled).toBe(true);
  });

  it("caixas de visível e iniciar com o Windows mandam o novo valor", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const visible = el.querySelector<HTMLInputElement>(`input[aria-describedby="visible-lead"]`)!;
    const autostart = el.querySelector<HTMLInputElement>(`input[aria-describedby="autostart-lead"]`)!;
    await act(async () => visible.click());
    expect(api.setVisible).toHaveBeenCalledWith(false);
    await act(async () => autostart.click());
    expect(api.setAutostart).toHaveBeenCalledWith(false);
  });

  it("avisos de tema e botão de atualização aparecem quando existem", async () => {
    const view = {
      ...base,
      warnings: ["Tema com erro (arquivo não encontrado): usando o padrão."],
      update: { label: "Atualizar para v0.2.1", enabled: true },
    };
    const { api } = fakeApi(view);
    const el = await render(api);
    expect(el.textContent).toContain("Tema com erro (arquivo não encontrado)");
    await act(async () => button(el, "Atualizar para v0.2.1").click());
    expect(api.installUpdate).toHaveBeenCalled();
  });

  it("acompanha mudanças que chegam pelo evento", async () => {
    const { api, push } = fakeApi();
    const el = await render(api);
    await act(async () => push({ ...base, update: { label: "Atualizando para v0.2.1…", enabled: false } }));
    expect(button(el, "Atualizando para v0.2.1…").disabled).toBe(true);
  });

  it("busca de atualizações: ligada por padrão, desmarcar desliga, com rótulo e ajuda", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const box = Array.from(el.querySelectorAll<HTMLInputElement>("input[type=checkbox]")).find((b) =>
      b.closest("label")?.textContent?.includes("Procurar atualizações automaticamente"),
    )!;
    expect(box.checked).toBe(true);
    await openTab(el, "Sobre");
    expect(el.querySelector(`#${box.getAttribute("aria-describedby")}`)?.textContent).toMatch(/não consulta o GitHub/);
    // Pelo teclado: o controle recebe o foco pelo Tab.
    expect(box.tabIndex).toBe(0);
    box.focus();
    expect(document.activeElement).toBe(box);
    await act(async () => box.click());
    expect(api.setAutoUpdate).toHaveBeenCalledWith(false);
    expect(box.checked).toBe(false);
  });

  it("uma ação que falha mostra aviso sem apagar a tela", async () => {
    const { api } = fakeApi();
    api.setAutostart = vi.fn(async () => Promise.reject(new Error("x")));
    const el = await render(api);
    const autostart = el.querySelector<HTMLInputElement>('input[aria-describedby="autostart-lead"]')!;
    await act(async () => autostart.click());
    expect(el.querySelector("[role=alert]")?.textContent).toContain("Não foi possível aplicar");
    expect(el.querySelector('output[for="notch-size"]')!.textContent).toBe("100%");
  });

  it("lê o estado de novo quando a tela volta a ter foco", async () => {
    const { api } = fakeApi();
    await render(api);
    await act(async () => window.dispatchEvent(new Event("focus")));
    expect(api.load).toHaveBeenCalledTimes(2);
  });

  it("mostra a linha de estado do Claude (spec 003, FR-017)", async () => {
    const el = await render(
      fakeApi({
        ...base,
        providers: [
          {
            provider: "claude",
            status: "needsAuth",
            noneReason: null,
            ring: null,
            windows: [],
            plan: null,
            fetchedAt: null,
            retryAt: null,
            nextAttemptAt: null,
          },
          {
            provider: "codex",
            status: "none",
            noneReason: "notInstalled",
            ring: null,
            windows: [],
            plan: null,
            fetchedAt: null,
            retryAt: null,
            nextAttemptAt: null,
          },
        ],
      }).api,
    );
    // Uma linha por IA, Codex abaixo do Claude (spec 005, FR-016), com o
    // ícone oficial, o nome, a última leitura e o estado (spec 011, FR-007).
    // Toda IA da lista tem linha; sem retrato, "sem dados" (spec 017).
    const rows = [...el.querySelectorAll(".provider-row")];
    expect(rows.map((r) => r.getAttribute("data-provider"))).toEqual(["claude", "codex", "grok"]);
    expect(rows.map((r) => r.querySelector(".provider-row__name")!.textContent)).toEqual(["Claude", "Codex", "Grok"]);
    expect(rows.map((r) => r.querySelector(".provider-row__detail")!.textContent)).toEqual([
      "login expirado",
      "não instalado",
      "sem dados",
    ]);
    expect(rows[0].querySelector('[data-logo="claude"]')).not.toBeNull();
    expect(rows[1].querySelector('[data-logo="codex"]')).not.toBeNull();
    expect(rows.slice(0, 2).map((r) => r.querySelector(".provider-row__state")!.getAttribute("aria-label"))).toEqual([
      "Não conectado",
      "Não conectado",
    ]);
    expect(rows[0].querySelector(".provider-row__state")!.getAttribute("role")).toBe("img");
    const empty = await render(fakeApi().api);
    // Sem nenhum retrato, uma linha por IA com "sem dados", sem aviso repetido.
    const emptyRows = [...empty.querySelectorAll(".provider-row__detail")].map((d) => d.textContent);
    expect(emptyRows).toEqual(["sem dados", "sem dados", "sem dados"]);
    expect(empty.textContent).not.toContain("Claude: sem dados");
  });

  it("Grok abaixo do Codex, com o ícone oficial e o estado (spec 012, história 3)", async () => {
    const row = (provider: "claude" | "codex" | "grok", over = {}) => ({
      provider,
      status: "ok" as const,
      noneReason: null,
      ring: null,
      windows: [],
      plan: null,
      fetchedAt: Date.now(),
      retryAt: null,
      nextAttemptAt: null,
      ...over,
    });
    const el = await render(
      fakeApi({
        ...base,
        providers: [row("claude"), row("codex"), row("grok", { status: "none", noneReason: "notInstalled", fetchedAt: null })],
      }).api,
    );
    const rows = [...el.querySelectorAll(".provider-row")];
    expect(rows.map((r) => r.getAttribute("data-provider"))).toEqual(["claude", "codex", "grok"]);
    expect(rows[2].querySelector(".provider-row__name")!.textContent).toBe("Grok");
    expect(rows[2].querySelector('[data-logo="grok"]')).not.toBeNull();
    expect(rows[2].querySelector(".provider-row__detail")!.textContent).toBe("não instalado");
    expect(rows[2].querySelector(".provider-row__state")!.getAttribute("aria-label")).toBe("Não conectado");
  });

  it("Copilot na quarta linha, com ícone e estado, e dá para subir na ordem (spec 018, história 3)", async () => {
    const row = (provider: "claude" | "codex" | "grok" | "copilot", over = {}) => ({
      provider,
      status: "ok" as const,
      noneReason: null,
      ring: null,
      windows: [],
      plan: null,
      fetchedAt: Date.now(),
      retryAt: null,
      nextAttemptAt: null,
      ...over,
    });
    const { api } = fakeApi({
      ...base,
      providers: [row("claude"), row("codex"), row("grok"), row("copilot")],
      notchProviders: [...base.notchProviders, { id: "copilot", shown: true }],
    });
    const el = await render(api);
    const rows = [...el.querySelectorAll(".provider-row")];
    expect(rows.map((r) => r.getAttribute("data-provider"))).toEqual(["claude", "codex", "grok", "copilot"]);
    expect(rows[3].querySelector(".provider-row__name")!.textContent).toBe("Copilot");
    expect(rows[3].querySelector('[data-logo="copilot"]')).not.toBeNull();
    expect(rows[3].querySelector('input[aria-label="Mostrar Copilot no notch"]')).not.toBeNull();
    const up = rows[3].querySelector<HTMLButtonElement>('button[aria-label="Subir Copilot"]')!;
    await act(async () => up.click());
    expect(api.setNotchProviders).toHaveBeenCalledWith([
      { id: "claude", shown: true },
      { id: "codex", shown: true },
      { id: "copilot", shown: true },
      { id: "grok", shown: true },
    ]);
  });

  it("Gemini na quinta linha, com nome, ícone, estado e as colunas No notch e Ordem (spec 021, issue 42)", async () => {
    const gemini = { ...okSnapshot, provider: "gemini" as const, fetchedAt: Date.now() - 2 * 60_000 };
    const notchProviders = (["claude", "codex", "grok", "copilot", "gemini"] as const).map((id) => ({ id, shown: true }));
    const { api } = fakeApi({ ...base, providers: [gemini], notchProviders });
    const el = await render(api);
    const rows = [...el.querySelectorAll("li.provider-row")];
    expect(rows).toHaveLength(5);
    const row = rows[4];
    expect(row.getAttribute("data-provider")).toBe("gemini");
    expect(row.querySelector(".provider-row__name")!.textContent).toBe("Gemini");
    expect(row.querySelector("svg.provider-row__logo")).not.toBeNull();
    expect(row.querySelector(".provider-row__state")!.getAttribute("aria-label")).toBe("Conectado");
    expect(row.querySelector(".provider-row__detail")!.textContent).toBe("lido há 2 min");
    const show = row.querySelector<HTMLInputElement>('input[aria-label="Mostrar Gemini no notch"]')!;
    expect(show.checked).toBe(true);
    // Última da lista: só sobe.
    expect(button(el, "Descer Gemini").getAttribute("aria-disabled")).toBe("true");
    await act(async () => button(el, "Subir Gemini").click());
    expect(vi.mocked(api.setNotchProviders).mock.calls[0][0].map((p) => p.id)).toEqual([
      "claude",
      "codex",
      "grok",
      "gemini",
      "copilot",
    ]);
    await act(async () => show.click());
    expect(vi.mocked(api.setNotchProviders).mock.lastCall![0].find((p) => p.id === "gemini")!.shown).toBe(false);
  });

  it("IA desmarcada: a linha diz que a leitura está desligada, sem a leitura antiga (spec 023, FR-004)", async () => {
    const codex = { ...okSnapshot, provider: "codex" as const, fetchedAt: Date.now() };
    const { api } = fakeApi({ ...base, providers: [codex] });
    const el = await render(api);
    const row = () => el.querySelector('li[data-provider="codex"]')!;
    const state = () => row().querySelector(".provider-row__state")!.getAttribute("aria-label");
    expect(state()).toBe("Conectado");
    await act(async () => row().querySelector("input")!.click());
    expect(state()).toBe("Leitura desligada");
    expect(row().querySelector(".provider-row__detail")!.textContent).toBe("desligada, sem leitura");
    expect(el.querySelector("#panel-providers")!.textContent).toMatch(/o app para de ler o consumo dela/);
  });

  it("tamanho reduzido para caber na tela: a Aparência diz quanto (spec 021, FR-003)", async () => {
    const { api, push } = fakeApi();
    const el = await render(api);
    const note = el.querySelector("#size-fitted")!;
    expect(note.textContent).toBe("");
    await act(async () => push({ ...base, scalePercent: 175, fittedPercent: 130 }));
    expect(note.textContent).toBe("O notch está em 130% para caber inteiro nesta tela.");
    expect(el.querySelector("#notch-size")!.getAttribute("aria-describedby")).toBe("size-fitted");
  });

  it("anel da semana: contínuo ou pontilhado, salvo pelo Rust (spec 013)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await openTab(el, "Aparência");
    const radios = [...el.querySelectorAll<HTMLInputElement>('input[name="week-ring"]')];
    expect(radios.map((r) => r.parentElement!.textContent)).toEqual(["Contínuo", "Pontilhado"]);
    const group = radios[0].closest('[role="radiogroup"]')!;
    expect(el.querySelector(`#${group.getAttribute("aria-labelledby")}`)!.textContent).toBe("Anel da semana");
    expect(radios[0].checked).toBe(true);
    await act(async () => radios[1].click());
    expect(api.setWeekRing).toHaveBeenCalledWith("dotted");
    expect(radios[1].checked).toBe(true);
  });

  it("mostra erro se o Rust não responder", async () => {
    const api = { ...fakeApi().api, load: vi.fn(async () => Promise.reject(new Error("x"))) };
    const el = await render(api);
    expect(el.querySelector("[role=alert]")).not.toBeNull();
  });
});

describe("atalho por seleção (spec 004b, história 2; spec 011, história 2)", () => {
  const warning = (el: HTMLElement) => el.querySelector("#shortcut-warning")!.textContent;
  // O atalho aparece em chips; o nome acessível diz o atalho por extenso.
  const preview = (el: HTMLElement) => el.querySelector("#shortcut-current")!.getAttribute("aria-label");
  const mod = (el: HTMLElement, label: string) =>
    [...el.querySelectorAll<HTMLLabelElement>(".shortcut__mod")].find((l) => l.textContent === label)!
      .querySelector("input")!;
  const keySelect = (el: HTMLElement) => el.querySelector<HTMLSelectElement>(".shortcut__key select")!;
  const pickKey = async (el: HTMLElement, key: string) =>
    act(async () => {
      keySelect(el).value = key;
      keySelect(el).dispatchEvent(new Event("change", { bubbles: true }));
    });
  const save = (el: HTMLElement) => button(el, "Salvar alterações");

  it("caixas Ctrl, Alt, Shift e Win, lista de teclas e prévia; nada de gravar teclas (FR-003, FR-004)", async () => {
    const el = await render(fakeApi().api);
    const field = el.querySelector("fieldset.shortcut")!;
    const title = el.querySelector(`#${field.getAttribute("aria-labelledby")}`)!;
    expect(title.textContent!.trim()).toBe("Atalho para mostrar e esconder");
    expect([...el.querySelectorAll(".shortcut__mod")].map((l) => l.textContent)).toEqual(["Ctrl", "Alt", "Shift", "Win"]);
    const options = [...keySelect(el).options].map((o) => o.value);
    expect(options[0]).toBe("");
    expect(options).toContain("A");
    expect(options).toContain("9");
    expect(options).toContain("F24");
    expect(options).not.toContain("F12");
    expect(keySelect(el).closest("label")!.textContent).toContain("Tecla");
    expect(preview(el)).toBe("Atalho: nenhum");
    expect(el.textContent).not.toContain("Gravar atalho");
  });

  it("Ctrl + Alt + N: a prévia mostra e o Rust registra (cenário 2)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => mod(el, "Ctrl").click());
    await act(async () => mod(el, "Alt").click());
    expect(api.setShortcut).not.toHaveBeenCalled();
    await pickKey(el, "N");
    expect(api.setShortcut).toHaveBeenCalledWith("Ctrl+Alt+N");
    expect(preview(el)).toBe("Atalho: Ctrl + Alt + N");
    expect(warning(el)).toBe("");
    expect(save(el).disabled).toBe(false);
  });

  it("fora das regras: aviso local, sem chamar o Rust, e Salvar desabilitado (cenário 4)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => mod(el, "Ctrl").click());
    await act(async () => mod(el, "Ctrl").click());
    await pickKey(el, "N");
    expect(warning(el)).toBe("Marque Ctrl, Alt, Shift ou Win junto com a tecla.");
    expect(save(el).disabled).toBe(true);
    await act(async () => mod(el, "Ctrl").click());
    await act(async () => mod(el, "Alt").click());
    await pickKey(el, "Q");
    expect(warning(el)).toContain("AltGr");
    expect(save(el).disabled).toBe(true);
    expect(api.setShortcut).not.toHaveBeenCalledWith("Ctrl+Alt+Q");
  });

  it("em uso por outro app: avisa, o anterior continua e o Salvar fica desabilitado (cenário 3, FR-005)", async () => {
    const { api } = fakeApi({ ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Shift+N" } });
    const el = await render(api);
    expect(el.querySelector("#shortcut-warning")!.getAttribute("role")).toBe("status");
    await pickKey(el, "M");
    expect(api.setShortcut).toHaveBeenCalledWith("Ctrl+Shift+M");
    expect(preview(el)).toBe("Atalho: Ctrl + Shift + M");
    expect(warning(el)).toBe("Essa combinação está em uso por outro app. O atalho Ctrl + Shift + N continua valendo.");
    expect(save(el).disabled).toBe(true);
    // Voltar à combinação que vale tira o aviso, sem chamar o Rust de novo.
    await pickKey(el, "N");
    expect(warning(el)).toBe("");
    expect(api.setShortcut).toHaveBeenCalledTimes(1);
  });

  it("sem atalho salvo, combinação em uso: aviso para escolher outra", async () => {
    const el = await render(fakeApi().api);
    await act(async () => mod(el, "Ctrl").click());
    await act(async () => mod(el, "Shift").click());
    await pickKey(el, "M");
    expect(warning(el)).toBe("Essa combinação está em uso por outro app. Escolha outra.");
  });

  it("aviso da abertura: o atalho salvo não pôde ser registrado", async () => {
    const el = await render(
      fakeApi({ ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Alt+N", shortcutError: "in_use" } }).api,
    );
    expect(preview(el)).toBe("Atalho: Ctrl + Alt + N");
    expect(mod(el, "Ctrl").checked && mod(el, "Alt").checked && !mod(el, "Shift").checked).toBe(true);
    expect(warning(el)).toBe(
      "O atalho salvo está em uso por outro app e não está funcionando. Escolha outra combinação.",
    );
  });

  it("Nenhuma na tecla remove o atalho (cenário 5, FR-006)", async () => {
    const { api } = fakeApi({ ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Alt+N" } });
    const el = await render(api);
    await pickKey(el, "");
    expect(api.clearShortcut).toHaveBeenCalled();
    expect(preview(el)).toBe("Atalho: nenhum");
  });

  it("Geral no layout novo: chaves com explicação, atalho em chips, Alterar abre as caixas e × remove (01/01/2027)", async () => {
    const { api } = fakeApi({ ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Shift+N" } });
    const el = await render(api);
    const switches = [...el.querySelectorAll<HTMLInputElement>('#panel-general input[role="switch"]')];
    expect(switches).toHaveLength(3);
    expect(el.querySelector(`#${switches[0].getAttribute("aria-describedby")}`)!.textContent).toMatch(/indicador flutuante/);
    expect(el.querySelector(`#${switches[1].getAttribute("aria-describedby")}`)!.textContent).toMatch(/tela cheia/);
    expect(el.querySelector(`#${switches[2].getAttribute("aria-describedby")}`)!.textContent).toMatch(/segundo plano/);
    expect([...el.querySelectorAll("#shortcut-current kbd")].map((k) => k.textContent)).toEqual(["Ctrl", "Shift", "N"]);
    const editor = el.querySelector<HTMLElement>("#shortcut-editor")!;
    expect(editor.hidden).toBe(true);
    await act(async () => button(el, "Alterar").click());
    expect(editor.hidden).toBe(false);
    expect(button(el, "Concluir").getAttribute("aria-expanded")).toBe("true");
    await act(async () => button(el, "Concluir").click());
    expect(editor.hidden).toBe(true);
    await act(async () => el.querySelector<HTMLButtonElement>('button[aria-label="Remover o atalho"]')!.click());
    expect(api.clearShortcut).toHaveBeenCalled();
    expect(el.querySelector("#shortcut-current")!.textContent).toMatch(/Nenhum/);
  });

  it("campos nativos, alcançáveis por Tab e com nome (cenário 6)", async () => {
    const el = await render(fakeApi().api);
    for (const input of el.querySelectorAll(".shortcut input, .shortcut select")) {
      expect(input.getAttribute("tabindex")).not.toBe("-1");
      expect(input.closest("label")!.textContent!.trim().length).toBeGreaterThan(0);
    }
  });
});

describe("menu lateral, Cancelar e Salvar (spec 008)", () => {
  const tabs = (el: HTMLElement) => [...el.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
  const panel = (el: HTMLElement, id: string) => el.querySelector<HTMLElement>(`#panel-${id}`)!;

  it("quatro seções com ícone decorativo; Geral selecionada ao abrir", async () => {
    const el = await render(fakeApi().api);
    const list = el.querySelector('[role="tablist"]')!;
    expect(list.getAttribute("aria-orientation")).toBe("vertical");
    expect(tabs(el).map((t) => t.textContent)).toEqual(["Geral", "Aparência", "Provedores", "Sobre"]);
    for (const t of tabs(el)) {
      expect(t.querySelector("svg")!.getAttribute("aria-hidden")).toBe("true");
      expect(el.querySelector(`#${t.getAttribute("aria-controls")}`)!.getAttribute("role")).toBe("tabpanel");
    }
    expect(tabs(el)[0].getAttribute("aria-selected")).toBe("true");
    expect(tabs(el)[0].tabIndex).toBe(0);
    expect(tabs(el)[1].tabIndex).toBe(-1);
    expect(panel(el, "general").hidden).toBe(false);
    expect(panel(el, "appearance").hidden).toBe(true);
  });

  it("cada ícone fica num quadrado colorido próprio da seção (spec 010, história 4)", async () => {
    const el = await render(fakeApi().api);
    expect(tabs(el).map((t) => t.querySelector(".settings__tile")!.className)).toEqual([
      "settings__tile settings__tile--general",
      "settings__tile settings__tile--appearance",
      "settings__tile settings__tile--providers",
      "settings__tile settings__tile--about",
    ]);
    for (const t of tabs(el)) expect(t.querySelector(".settings__tile")!.getAttribute("aria-hidden")).toBe("true");
  });

  it("setas, Home e End trocam a seção e levam o foco junto", async () => {
    const el = await render(fakeApi().api);
    const key = (t: HTMLElement, k: string) =>
      act(async () => t.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true })));
    tabs(el)[0].focus();
    await key(tabs(el)[0], "ArrowDown");
    expect(tabs(el)[1].getAttribute("aria-selected")).toBe("true");
    expect(document.activeElement).toBe(tabs(el)[1]);
    await key(tabs(el)[1], "End");
    expect(tabs(el)[3].getAttribute("aria-selected")).toBe("true");
    await key(tabs(el)[3], "ArrowDown");
    expect(tabs(el)[0].getAttribute("aria-selected")).toBe("true");
    await key(tabs(el)[0], "ArrowUp");
    expect(tabs(el)[3].getAttribute("aria-selected")).toBe("true");
    await key(tabs(el)[3], "Home");
    expect(tabs(el)[0].getAttribute("aria-selected")).toBe("true");
  });

  it("esconder com um app em tela cheia: chave na Geral, ligada por padrão, e o Cancelar volta (spec 022)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const input = [...panel(el, "general").querySelectorAll("label")]
      .find((l) => l.textContent!.includes("Esconder com um app em tela cheia"))!
      .querySelector("input")!;
    expect(input.checked).toBe(true);
    expect(el.querySelector(`#${input.getAttribute("aria-describedby")}`)!.textContent).toMatch(/Jogos, vídeos/);
    await act(async () => input.click());
    expect(api.setHideInFullscreen).toHaveBeenCalledWith(false);
    expect(input.checked).toBe(false);
    await act(async () => pressEsc());
    expect(api.setHideInFullscreen).toHaveBeenLastCalledWith(true);
  });

  it("cada opção fica na seção combinada (FR-003)", async () => {
    const el = await render(fakeApi({ ...base, update: { label: "Atualizar para v1.0.0", enabled: true } }).api);
    const text = (id: string) => panel(el, id).textContent!;
    expect(text("general")).toMatch(/Mostrar o notch na tela/);
    expect(text("general")).toMatch(/Iniciar com o Windows/);
    expect(panel(el, "general").querySelector(".shortcut")).not.toBeNull();
    expect(text("appearance")).toMatch(/Forma do notch/);
    expect(text("appearance")).toMatch(/Modo/);
    expect(text("appearance")).toMatch(/Ao aparecer e sumir/);
    expect(text("appearance")).toMatch(/Opacidade em repouso/);
    expect(text("appearance")).toMatch(/Tamanho/);
    expect(text("appearance")).toMatch(/100%/);
    expect(text("providers")).toMatch(/Claude/);
    expect(text("about")).toMatch(/AI Notch v0\.2\.0/);
    expect(text("about")).toMatch(/Atualizar para v1\.0\.0/);
    expect(text("about")).toMatch(/Procurar atualizações automaticamente/);
    expect(text("about")).toMatch(/Política de privacidade/);
    expect(text("about")).toMatch(/Política de assinatura de código/);
  });

  it("os links do Sobre pedem ao Rust só a chave do link (FR-010)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => button(el, "Política de privacidade").click());
    await act(async () => button(el, "Política de assinatura de código").click());
    expect(api.openPolicyLink).toHaveBeenNthCalledWith(1, "privacy");
    expect(api.openPolicyLink).toHaveBeenNthCalledWith(2, "signing");
  });

  it("Salvar não fecha: desabilita, confirma e vira a referência do Cancelar (spec 011, história 1)", async () => {
    const { api } = fakeApi();
    // Estado que guarda cada mudança, como o Rust.
    let state = base;
    api.setShape = vi.fn(async (shape) => (state = { ...state, appearance: { ...state.appearance, shape } }));
    api.setEffect = vi.fn(async (effect) => (state = { ...state, appearance: { ...state.appearance, effect } }));
    const el = await render(api);
    const saved = () => el.querySelector(".settings__saved")!;
    expect(button(el, "Salvar alterações").disabled).toBe(true);
    expect(saved().getAttribute("role")).toBe("status");
    expect(saved().textContent).toBe("");
    const shapes = () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]');
    await act(async () => shapes()[1].click());
    expect(button(el, "Salvar alterações").disabled).toBe(false);
    await act(async () => button(el, "Salvar alterações").click());
    expect(api.closeWindow).not.toHaveBeenCalled();
    expect(button(el, "Salvar alterações").disabled).toBe(true);
    expect(saved().textContent).toBe("Alterações salvas");
    // Outra mudança habilita de novo e tira a confirmação.
    await act(async () => openTab(el, "Aparência"));
    const fade = el.querySelector<HTMLInputElement>('input[name="reveal-effect"][value="slide"]')!;
    await act(async () => fade.click());
    expect(button(el, "Salvar alterações").disabled).toBe(false);
    expect(saved().textContent).toBe("Alterações pendentes");
    // Cancelar só desfaz o que veio depois do Salvar.
    await act(async () => pressEsc());
    expect(api.setEffect).toHaveBeenLastCalledWith("fade");
    // A forma salva (Cartão) é a referência: nunca volta para a Pílula.
    expect(api.setShape).not.toHaveBeenCalledWith("pill");
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("Salvar desabilitado enquanto o atalho escolhido está em uso (spec 011, FR-005)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    expect(button(el, "Salvar alterações").disabled).toBe(false);
    const ctrl = [...el.querySelectorAll<HTMLLabelElement>(".shortcut__mod")][0].querySelector("input")!;
    const shift = [...el.querySelectorAll<HTMLLabelElement>(".shortcut__mod")][2].querySelector("input")!;
    await act(async () => ctrl.click());
    await act(async () => shift.click());
    const select = el.querySelector<HTMLSelectElement>(".shortcut__key select")!;
    await act(async () => {
      select.value = "M";
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(button(el, "Salvar alterações").disabled).toBe(true);
  });

  it("Cancelar volta o que mudou ao valor da abertura e fecha", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const card = el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1];
    await act(async () => card.click());
    await act(async () => pressEsc());
    expect(api.setShape).toHaveBeenLastCalledWith("pill");
    expect(api.closeWindow).toHaveBeenCalled();
    // Sem mudança, Cancelar só fecha.
    const fresh = fakeApi();
    await render(fresh.api);
    await act(async () => pressEsc());
    expect(fresh.api.setShape).not.toHaveBeenCalled();
    expect(fresh.api.closeWindow).toHaveBeenCalled();
  });

  it("o X da janela faz o mesmo que Cancelar (FR-006)", async () => {
    const { api } = fakeApi();
    let closeHandler: (() => void) | null = null;
    api.onCloseRequested = vi.fn((h: () => void) => {
      closeHandler = h;
      return () => {};
    });
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="reveal-effect"]')[3].click());
    await act(async () => closeHandler!());
    expect(api.setEffect).toHaveBeenLastCalledWith("fade");
    expect(api.closeWindow).toHaveBeenCalled();
  });

  it("falha ao desfazer: a tela fica aberta com o aviso (FR-009)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    api.setShape = vi.fn(async () => Promise.reject(new Error("x")));
    await act(async () => pressEsc());
    expect(api.closeWindow).not.toHaveBeenCalled();
    expect(el.querySelector('[role="alert"]')!.textContent).toMatch(/Não foi possível/);
  });

  it("mudança que chega por fora não é desfeita por Cancelar (FR-008)", async () => {
    const { api, push } = fakeApi();
    const el = await render(api);
    await act(async () => push({ ...base, update: { label: "Atualizar para v1.0.0", enabled: true } }));
    // Notch escondido pela bandeja com a tela aberta.
    await act(async () => push({ ...base, visible: false }));
    expect(button(el, "Salvar alterações").disabled).toBe(true);
    await act(async () => pressEsc());
    expect(api.setShape).not.toHaveBeenCalled();
    expect(api.setVisible).not.toHaveBeenCalled();
  });

  it("Cancelar volta as 9 preferências ao valor da abertura (SC-002)", async () => {
    const { api, push } = fakeApi();
    const el = await render(api);
    const box = (label: string) =>
      [...el.querySelectorAll("label")].find((l) => l.textContent!.includes(label))!.querySelector("input")!;
    await act(async () => box("Mostrar o notch na tela").click());
    await act(async () => box("Iniciar com o Windows").click());
    // O resto chega já aplicado (prévia), como depois de mexer na tela ou arrastar a borda.
    await act(async () =>
      push({
        ...base,
        visible: false,
        autostart: false,
        scale: 1.37,
        autoUpdate: false,
        appearance: {
          ...base.appearance,
          mode: "hover",
          shape: "card",
          effect: "zoom",
          restOpacityPercent: 50,
          shortcut: "Ctrl+Alt+N",
        },
      }),
    );
    await act(async () => pressEsc());
    expect(api.setVisible).toHaveBeenLastCalledWith(true);
    expect(api.setVisibilityMode).toHaveBeenLastCalledWith("always");
    expect(api.setShape).toHaveBeenLastCalledWith("pill");
    expect(api.setEffect).toHaveBeenLastCalledWith("fade");
    expect(api.setRestOpacity).toHaveBeenLastCalledWith(100);
    expect(api.setScaleExact).toHaveBeenLastCalledWith(1.15);
    expect(api.setAutostart).toHaveBeenLastCalledWith(true);
    expect(api.setAutoUpdate).toHaveBeenLastCalledWith(true);
    expect(api.clearShortcut).toHaveBeenCalledTimes(1);
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("atalho de abertura volta pelo setShortcut", async () => {
    const opened = { ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Alt+N" } };
    const { api, push } = fakeApi(opened);
    await render(api);
    await act(async () => push({ ...opened, appearance: { ...opened.appearance, shortcut: null } }));
    await act(async () => pressEsc());
    expect(api.setShortcut).toHaveBeenCalledWith("Ctrl+Alt+N");
    expect(api.closeWindow).toHaveBeenCalled();
  });

  it("sistema recusa voltar o atalho: a tela fica aberta com aviso próprio (FR-009)", async () => {
    const opened = { ...base, appearance: { ...base.appearance, shortcut: "Ctrl+Alt+N" } };
    const { api, push } = fakeApi(opened);
    const changed = { ...opened, appearance: { ...opened.appearance, shortcut: null } };
    api.setShortcut = vi.fn(async () => ({
      ...changed,
      appearance: { ...changed.appearance, shortcutError: "in_use" as const },
    }));
    const el = await render(api);
    await act(async () => push(changed));
    await act(async () => pressEsc());
    expect(api.closeWindow).not.toHaveBeenCalled();
    expect(el.querySelector('[role="alert"]')!.textContent).toMatch(/desfazer todas as mudanças/);
    expect(button(el, "Salvar alterações").disabled).toBe(false);
  });

  it("um segundo Cancelar no meio do primeiro é ignorado", async () => {
    const { api } = fakeApi();
    let release!: () => void;
    api.setShape = vi.fn(
      (shape: "pill" | "card" | "drop") =>
        new Promise<SettingsView>((ok) => {
          release = () => ok({ ...base, appearance: { ...base.appearance, shape } });
          if (shape === "card") release();
        }),
    );
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    await act(async () => pressEsc());
    expect(button(el, "Descartar").getAttribute("aria-disabled")).toBe("true");
    await act(async () => pressEsc());
    await act(async () => release());
    expect(api.setShape).toHaveBeenCalledTimes(2);
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("Cancelar espera a mudança ainda em andamento antes de desfazer", async () => {
    const { api } = fakeApi();
    let release!: () => void;
    api.setRestOpacity = vi.fn(
      (percent: number) =>
        new Promise<SettingsView>((ok) => {
          const next = { ...base, appearance: { ...base.appearance, restOpacityPercent: percent } };
          if (percent === 100) ok(next);
          else release = () => ok(next);
        }),
    );
    const el = await render(api);
    await openTab(el, "Aparência");
    const slider = el.querySelector<HTMLInputElement>('input[type="range"]')!;
    await act(async () => {
      const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
      set.call(slider, "50");
      slider.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(button(el, "Salvar alterações").disabled).toBe(false);
    await act(async () => pressEsc());
    await act(async () => release());
    expect(api.setRestOpacity).toHaveBeenLastCalledWith(100);
    expect(api.closeWindow).toHaveBeenCalled();
  });

  it("Esc faz o mesmo que Cancelar", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    expect(api.setShape).toHaveBeenLastCalledWith("pill");
    expect(api.closeWindow).toHaveBeenCalled();
  });

  it("Atualizar não é desfeito pelo Cancelar (US2, cenário 6)", async () => {
    const withUpdate = { ...base, update: { label: "Atualizar para v1.0.0", enabled: true } };
    const { api } = fakeApi(withUpdate);
    const el = await render(api);
    await openTab(el, "Sobre");
    await act(async () => button(el, "Atualizar para v1.0.0").click());
    await act(async () => pressEsc());
    expect(api.installUpdate).toHaveBeenCalledTimes(1);
    for (const fn of [api.setVisible, api.setShape, api.setAutoUpdate, api.setScaleExact, api.clearShortcut])
      expect(fn).not.toHaveBeenCalled();
    expect(api.closeWindow).toHaveBeenCalled();
  });

  it("falha ao abrir um link mostra o aviso", async () => {
    const { api } = fakeApi();
    api.openPolicyLink = vi.fn(async () => Promise.reject(new Error("x")));
    const el = await render(api);
    await act(async () => button(el, "Política de privacidade").click());
    expect(el.querySelector('[role="alert"]')!.textContent).toMatch(/Não foi possível/);
  });
});

// Revisão de QA da spec 011.
describe("spec 011: atalho, Salvar e Provedores (revisão de QA)", () => {
  const mod = (el: HTMLElement, label: string) =>
    [...el.querySelectorAll<HTMLLabelElement>(".shortcut__mod")].find((l) => l.textContent === label)!
      .querySelector("input")!;
  const pickKey = async (el: HTMLElement, key: string) =>
    act(async () => {
      const select = el.querySelector<HTMLSelectElement>(".shortcut__key select")!;
      select.value = key;
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
  const warning = (el: HTMLElement) => el.querySelector("#shortcut-warning")!.textContent;
  const withShortcut = (shortcut: string | null, shortcutError: SettingsView["appearance"]["shortcutError"] = null) => ({
    ...base,
    appearance: { ...base.appearance, shortcut, shortcutError },
  });

  it("Cancelar espera o pedido do atalho a caminho e então o desfaz", async () => {
    const { api } = fakeApi(withShortcut("Ctrl+Alt+N"));
    let release!: () => void;
    api.setShortcut = vi.fn(
      (text: string) =>
        new Promise<SettingsView>((ok) => {
          if (text === "Ctrl+Alt+N") ok(withShortcut(text));
          else release = () => ok(withShortcut(text));
        }),
    );
    const el = await render(api);
    await act(async () => mod(el, "Shift").click());
    expect(api.setShortcut).toHaveBeenCalledWith("Ctrl+Alt+Shift+N");
    expect(button(el, "Salvar alterações").disabled).toBe(true);
    await act(async () => pressEsc());
    expect(api.closeWindow).not.toHaveBeenCalled();
    await act(async () => release());
    expect(api.setShortcut).toHaveBeenLastCalledWith("Ctrl+Alt+N");
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("pedido do atalho que falha: aviso, campos de volta e Salvar liberado depois", async () => {
    const { api } = fakeApi(withShortcut("Ctrl+Alt+N"));
    api.setShortcut = vi.fn(async () => Promise.reject(new Error("x")));
    const el = await render(api);
    await pickKey(el, "M");
    expect(warning(el)).toBe("Não foi possível aplicar o atalho. Tente de novo.");
    expect(el.querySelector<HTMLSelectElement>(".shortcut__key select")!.value).toBe("N");
    expect(el.querySelector("#shortcut-current")!.getAttribute("aria-label")).toBe("Atalho: Ctrl + Alt + N");
    expect(el.textContent).not.toContain("verificando");
    // Os campos voltaram ao que vale: outra mudança pode ser salva.
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    expect(button(el, "Salvar alterações").disabled).toBe(false);
  });

  it("mudanças rápidas: só a resposta do último pedido vale, e a recusa aparece", async () => {
    const { api } = fakeApi(withShortcut("Ctrl+N"));
    const waiting: (() => void)[] = [];
    api.setShortcut = vi.fn(
      (text: string) =>
        new Promise<SettingsView>((ok) => {
          waiting.push(() =>
            ok(text === "Ctrl+Alt+Shift+N" ? withShortcut("Ctrl+N", "refused") : withShortcut(text)),
          );
        }),
    );
    const el = await render(api);
    await act(async () => mod(el, "Alt").click());
    await act(async () => mod(el, "Shift").click());
    expect(el.textContent).toContain("verificando");
    // A resposta velha (Ctrl+Alt+N) chega primeiro e não desmarca o Shift.
    await act(async () => waiting[0]());
    expect(mod(el, "Shift").checked).toBe(true);
    await act(async () => waiting[1]());
    expect(mod(el, "Shift").checked).toBe(true);
    expect(warning(el)).toBe("Essa combinação está em uso por outro app. O atalho Ctrl + N continua valendo.");
    expect(button(el, "Salvar alterações").disabled).toBe(true);
  });

  it("recusa antiga não aparece para uma combinação nova a caminho", async () => {
    const { api } = fakeApi(withShortcut("Ctrl+Shift+N"));
    let release!: () => void;
    const setShortcut = api.setShortcut;
    const el = await render(api);
    await pickKey(el, "M");
    expect(warning(el)).toContain("em uso");
    api.setShortcut = vi.fn(
      (text: string) => new Promise<SettingsView>((ok) => (release = () => ok(withShortcut(text)))),
    );
    void setShortcut;
    await pickKey(el, "K");
    expect(warning(el)).toBe("");
    await act(async () => release());
    expect(warning(el)).toBe("");
  });

  it("depois de Salvar, Cancelar sem mudança fecha sem chamar nada; Esc e X também", async () => {
    for (const how of ["esc", "x"] as const) {
      const { api } = fakeApi();
      let closeRequested: () => void = () => {};
      api.onCloseRequested = vi.fn((h: () => void) => {
        closeRequested = h;
        return () => {};
      });
      let state = base;
      api.setShape = vi.fn(async (shape) => (state = { ...state, appearance: { ...state.appearance, shape } }));
      const el = await render(api);
      await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
      await act(async () => button(el, "Salvar alterações").click());
      if (how === "esc") await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
      if (how === "x") await act(async () => closeRequested());
      expect(api.setShape).toHaveBeenCalledTimes(1);
      expect(api.closeWindow).toHaveBeenCalledTimes(1);
    }
    // Três janelas no mesmo teste: em máquina carregada passa dos 5 s padrão.
  }, 15_000);

  it("depois de Salvar, mudança que chega por fora não é desfeita (008 FR-008)", async () => {
    const { api, push } = fakeApi();
    let state = base;
    api.setShape = vi.fn(async (shape) => (state = { ...state, appearance: { ...state.appearance, shape } }));
    const el = await render(api);
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    await act(async () => button(el, "Salvar alterações").click());
    await act(async () => push({ ...state, visible: false }));
    await act(async () => pressEsc());
    expect(api.setVisible).not.toHaveBeenCalled();
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("ícone de estado: conectado, não conectado, verificando e sem dados (FR-007)", async () => {
    const snap = (over: Partial<SettingsView["providers"][number]>) => ({
      provider: "claude" as const,
      status: "ok" as const,
      noneReason: null,
      ring: null,
      windows: [],
      plan: null,
      fetchedAt: 1,
      retryAt: null,
      nextAttemptAt: null,
      ...over,
    });
    const cases: [Partial<SettingsView["providers"][number]>, string][] = [
      [{ status: "ok" }, "Conectado"],
      [{ status: "stale" }, "Conectado"],
      [{ status: "none", noneReason: "nothingMeasured" }, "Conectado"],
      [{ status: "needsAuth" }, "Não conectado"],
      [{ status: "none", noneReason: "notConnected" }, "Não conectado"],
      [{ status: "none", noneReason: null, fetchedAt: null }, "Verificando"],
      [{ status: "error", fetchedAt: null }, "Sem dados"],
    ];
    for (const [over, label] of cases) {
      const el = await render(fakeApi({ ...base, providers: [snap(over)] }).api);
      const state = el.querySelector(".provider-row__state")!;
      expect(state.getAttribute("aria-label")).toBe(label);
      expect(state.getAttribute("title")).toBe(label);
    }
  });
});

describe("nova Aparência (spec 015)", () => {
  const withPreview: SettingsView = {
    ...base,
    providers: [okSnapshot],
    preview: { ...defaultState, visibility: { ...defaultState.visibility, edge: "top", effect: "fade", effectMs: 200 } },
  };

  it("pré-visualização ao vivo: o notch com os dados, sem legenda (FR-004; spec 016)", async () => {
    const el = await render(fakeApi(withPreview).api);
    await openTab(el, "Aparência");
    const preview = el.querySelector(".preview")!;
    expect(preview.querySelector("#preview-title")!.textContent).toBe("Pré-visualização ao vivo");
    expect(preview.querySelector(".notch .ring")).not.toBeNull();
    // Spec 016: sem a legenda das escolhas embaixo do notch.
    expect(preview.querySelector(".preview__caption")).toBeNull();
  });

  it("sem o notch, a pré-visualização não aparece", async () => {
    const el = await render(fakeApi().api);
    expect(el.querySelector(".preview")).toBeNull();
  });

  it("Testar animação: o notch some com o efeito e volta (FR-004)", async () => {
    vi.useFakeTimers();
    try {
      const el = await render(fakeApi(withPreview).api);
      const frame = () => el.querySelector(".preview__frame")!;
      const test = button(el, "Testar animação");
      await act(async () => test.click());
      expect(frame().classList.contains("notch-frame--concealed")).toBe(true);
      expect(test.getAttribute("aria-disabled")).toBe("true");
      await act(async () => vi.advanceTimersByTime(200 + PREVIEW_PAUSE_MS));
      expect(frame().classList.contains("notch-frame--concealed")).toBe(false);
      await act(async () => vi.advanceTimersByTime(200));
      expect(test.getAttribute("aria-disabled")).toBe("false");
    } finally {
      vi.useRealTimers();
    }
  });

  it("formas em cartões com desenho; anel e modo em grupos; efeitos em pílulas (FR-005, FR-006, FR-008)", async () => {
    const el = await render(fakeApi().api);
    const cards = [...el.querySelectorAll(".shape-card")];
    expect(cards.map((c) => c.textContent)).toEqual(["Pílula", "Cartão"]);
    expect(cards.every((c) => c.querySelector("svg.shape-card__icon[aria-hidden='true']"))).toBe(true);
    expect(el.querySelectorAll('[role="radiogroup"] .segmented input[type="radio"]')).toHaveLength(4);
    expect(el.querySelectorAll(".chip input[name='reveal-effect']")).toHaveLength(6);
  });

  it("slider de tamanho de 50% a 175% do padrão, pelo Rust (FR-006; padrão = 100%)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    const size = el.querySelector<HTMLInputElement>("#notch-size")!;
    expect([size.min, size.max, size.step, size.value]).toEqual(["50", "175", "5", "100"]);
    await act(async () => {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
      setter.call(size, "130");
      size.dispatchEvent(new Event("input", { bubbles: true }));
    });
    // 130% do padrão: a escala é 1,3 × 1,15.
    expect(api.setScaleExact).toHaveBeenCalledWith((130 * 1.15) / 100);
    expect(button(el, "Tamanho padrão").textContent).toBe("Padrão");
  });

  it("Descartar desfaz e a janela continua aberta; mostra Alterações pendentes (FR-007)", async () => {
    const { api } = fakeApi();
    let state = base;
    api.setShape = vi.fn(async (shape) => (state = { ...state, appearance: { ...state.appearance, shape } }));
    const el = await render(api);
    const status = () => el.querySelector(".settings__saved")!;
    expect(button(el, "Descartar").getAttribute("aria-disabled")).toBe("true");
    await act(async () => el.querySelectorAll<HTMLInputElement>('input[name="notch-shape"]')[1].click());
    expect(status().textContent).toBe("Alterações pendentes");
    expect(button(el, "Descartar").getAttribute("aria-disabled")).toBe("false");
    await act(async () => button(el, "Descartar").click());
    expect(api.setShape).toHaveBeenLastCalledWith("pill");
    expect(api.closeWindow).not.toHaveBeenCalled();
    expect(status().textContent).toBe("");
    expect(button(el, "Descartar").getAttribute("aria-disabled")).toBe("true");
    // Esc continua desfazendo e fechando.
    await act(async () => pressEsc());
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  });

  it("slider: o marcador fica no valor arrastado e o Descartar volta o tamanho (revisão de QA)", async () => {
    const { api } = fakeApi();
    let state = base;
    const pending: Array<() => void> = [];
    api.setScaleExact = vi.fn(
      (scale: number) =>
        new Promise<SettingsView>((done) =>
          pending.push(() => done((state = { ...state, scale, scalePercent: Math.round((scale / 1.15) * 100), isDefaultSize: scale === 1.15 }))),
        ),
    );
    const el = await render(api);
    const size = el.querySelector<HTMLInputElement>("#notch-size")!;
    const drag = async (v: string) =>
      act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(size, v);
        size.dispatchEvent(new Event("input", { bubbles: true }));
      });
    await drag("120");
    // O controle anda de 5 em 5 pontos do padrão (100%).
    expect(size.step).toBe("5");
    await drag("140");
    // Antes da resposta, o marcador e o número já mostram o arrastado.
    expect(size.value).toBe("140");
    expect(el.querySelector(".size-buttons output")!.textContent).toBe("140%");
    // A resposta do passo antigo chega por último e não vale.
    await act(async () => {
      pending[1]();
      pending[0]();
    });
    expect(el.querySelector(".size-buttons output")!.textContent).toBe("140%");
    const discard = act(async () => button(el, "Descartar").click());
    await act(async () => {
      while (pending.length < 3) await Promise.resolve();
      pending[2]();
    });
    await discard;
    expect(api.setScaleExact).toHaveBeenLastCalledWith(1.15);
    expect(api.closeWindow).not.toHaveBeenCalled();
  });

  it("alto contraste: a opção escolhida ganha contorno do sistema; Descartar e Testar não perdem o foco", async () => {
    const css = readFileSync(resolve(__dirname, "settings.css"), "utf8");
    expect(css).toMatch(/@media \(forced-colors: active\) \{[\s\S]*?\.segmented label:has\(input:checked\)[\s\S]*?Highlight/);
    const el = await render(fakeApi(withPreview).api);
    for (const name of ["Descartar", "Testar animação"]) expect(button(el, name).hasAttribute("disabled")).toBe(false);
  });

  it("tela escura com destaque lilás; vence o fundo transparente do notch (FR-004)", () => {
    const css = readFileSync(resolve(__dirname, "settings.css"), "utf8");
    expect(css).toMatch(/color-scheme: dark;/);
    expect(css).toMatch(/html,\s*body,\s*#root \{[^}]*background: var\(--bg\);/);
    expect(css).toMatch(/\.shape-card:has\(input:checked\)/);
  });
});

describe("spec 016: IAs no notch, menu à esquerda e Aparência reorganizada", () => {
  const rows = (el: HTMLElement) => [...el.querySelectorAll<HTMLLIElement>(".provider-row")];

  it("liga, desliga e muda a ordem das IAs, pelo Rust (FR-001, FR-002)", async () => {
    const { api } = fakeApi();
    const el = await render(api);
    await openTab(el, "Provedores");
    expect(rows(el).map((r) => r.dataset.provider)).toEqual(["claude", "codex", "grok"]);
    // As opções ficam na mesma linha do estado, sem repetir a lista.
    expect(el.querySelectorAll(".provider-rows")).toHaveLength(1);
    expect(rows(el)[1].querySelector(".provider-row__state")).not.toBeNull();
    expect(rows(el)[1].querySelector("input")!.getAttribute("aria-label")).toBe("Mostrar Codex no notch");
    await act(async () => rows(el)[1].querySelector("input")!.click());
    expect(api.setNotchProviders).toHaveBeenLastCalledWith([
      { id: "claude", shown: true },
      { id: "codex", shown: false },
      { id: "grok", shown: true },
    ]);
    await act(async () => button(el, "Subir Grok").click());
    expect(rows(el).map((r) => r.dataset.provider)).toEqual(["claude", "grok", "codex"]);
    // Nas pontas, a seta não faz nada (e não perde o foco).
    expect(button(el, "Subir Claude").getAttribute("aria-disabled")).toBe("true");
    const calls = vi.mocked(api.setNotchProviders).mock.calls.length;
    await act(async () => button(el, "Subir Claude").click());
    expect(vi.mocked(api.setNotchProviders).mock.calls.length).toBe(calls);
  });

  it("a última IA ligada não desliga; Descartar volta a lista (FR-003, FR-007)", async () => {
    const one: SettingsView = {
      ...base,
      notchProviders: [
        { id: "claude", shown: true },
        { id: "codex", shown: false },
        { id: "grok", shown: false },
      ],
    };
    const { api } = fakeApi(one);
    const el = await render(api);
    await openTab(el, "Provedores");
    const first = rows(el)[0].querySelector("input")!;
    expect(first.getAttribute("aria-disabled")).toBe("true");
    await act(async () => first.click());
    expect(api.setNotchProviders).not.toHaveBeenCalled();
    expect(el.querySelector<HTMLElement>("#notch-providers-last")!.hidden).toBe(false);
    await act(async () => button(el, "Descer Claude").click());
    expect(el.querySelector(".settings__saved")!.textContent).toBe("Alterações pendentes");
    await act(async () => button(el, "Descartar").click());
    expect(api.setNotchProviders).toHaveBeenLastCalledWith(one.notchProviders);
    // Esc (e o X, que usa o mesmo caminho) também volta a lista e fecha.
    await act(async () => button(el, "Descer Claude").click());
    vi.mocked(api.setNotchProviders).mockClear();
    await act(async () => pressEsc());
    expect(api.setNotchProviders).toHaveBeenCalledWith(one.notchProviders);
    expect(api.closeWindow).toHaveBeenCalledTimes(1);
  }, 15_000);

  it("menu lateral à esquerda e Aparência na ordem da imagem, sem legenda (FR-004, FR-005)", async () => {
    const css = readFileSync(resolve(__dirname, "settings.css"), "utf8");
    expect(css).toMatch(/\.settings__tab \{[^}]*justify-content: flex-start;/);
    const el = await render(fakeApi().api);
    const cards = [...el.querySelectorAll("#panel-appearance > .card")];
    const titles = cards.map((c) => [...c.querySelectorAll(".card__title")].map((t) => t.textContent));
    expect(titles).toEqual([
      ["Forma do notch", "Ao aparecer e sumir"],
      ["Anel da semana", "Modo de exibição"],
      [],
    ]);
    expect(cards[2].querySelector("#rest-opacity")).not.toBeNull();
    expect(cards[2].querySelector("#notch-size")).not.toBeNull();
    expect(el.querySelector(".preview__caption")).toBeNull();
  });
});
