import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { applyCssVars, CARD_SIZE, revealDuration, stripBox, themeToCss } from "./themeToCss";
import { defaultState } from "./fixtures";
import type { NotchState } from "./types";

describe("themeToCss", () => {
  it("traço e duração do modo escondido (spec 004)", () => {
    const vars = themeToCss(defaultState);
    expect(vars["--notch-strip-color"]).toBe("#000000B3");
    expect(vars["--notch-strip-thickness"]).toBe("6px");
    expect(vars["--notch-reveal-duration"]).toBe("180ms");
    // A 200%, 6 px lógicos seriam 12 px físicos: limitado aos 8 da região.
    expect(themeToCss(defaultState, 2)["--notch-strip-thickness"]).toBe("4px");
    // Reduzir movimento e efeito "Nenhum" zeram a duração (FR-014).
    expect(themeToCss(defaultState, 1, true)["--notch-reveal-duration"]).toBe("0ms");
    const none = { ...defaultState, visibility: { ...defaultState.visibility, effect: "none" as const } };
    expect(revealDuration(none, false)).toBe(0);
  });

  it("traço mais curto, centralizado e com borda (spec 004b, R1)", () => {
    const vars = themeToCss(defaultState);
    // Pílula de 200 px em x = 10: traço de 100 px, começando em 60.
    expect(vars["--notch-strip-width"]).toBe("100px");
    expect(vars["--notch-strip-left"]).toBe("60px");
    expect(vars["--notch-strip-border"]).toBe("#FFFFFF66");
    // Cantos do lado de fora com o raio da espessura (6 px), limitado a 200%.
    expect(vars["--notch-strip-radius"]).toBe("6px");
    expect(themeToCss(defaultState, 2)["--notch-strip-radius"]).toBe("4px");
  });

  it("largura do traço bate com a região do Rust (tabela compartilhada)", () => {
    const table = JSON.parse(
      readFileSync(resolve(process.cwd(), "tests/fixtures/strip-width-cases.json"), "utf8"),
    ) as { cases: Array<Record<string, number>> };
    for (const c of table.cases) {
      const box = stripBox(c.pillX, c.pillWidth, c.stripLength);
      const x = Math.floor(box.left * c.scale + 0.5);
      const right = Math.floor((box.left + box.width) * c.scale + 0.5);
      expect({ x, width: right - x }).toEqual({ x: c.x, width: c.width });
    }
  });

  it("converte cada campo na variável do contrato", () => {
    expect(themeToCss(defaultState)).toMatchObject({
      "--notch-width": "200px",
      "--notch-height": "36px",
      "--notch-radius": "18px",
      "--notch-bg": "#111111F2",
      "--notch-fg": "#F5F5F5",
      "--notch-border-color": "#FFFFFF1A",
      "--notch-border-width": "1px",
      "--notch-shadow": "0px 2px 8px #00000059",
      "--notch-font-family": '"Segoe UI Variable", "Segoe UI", sans-serif',
      "--notch-font-size": "13px",
      "--notch-font-weight": "600",
      "--notch-opacity": "1",
      "--notch-icon-display": "inline-block",
      "--notch-icon-size": "16px",
      "--notch-gap": "7px",
      "--notch-margin": "10px",
    });
  });

  it("converte a seção usage nas variáveis do anel e do card (spec 003)", () => {
    expect(themeToCss(defaultState)).toMatchObject({
      "--notch-x": "10px",
      "--notch-y": "10px",
      "--ring-normal": "#4ADE80",
      "--ring-warning": "#FBBF24",
      "--ring-critical": "#F87171",
      "--ring-track": "#FFFFFF26",
      "--ring-stale-opacity": "0.45",
      "--ring-width": "3px",
      "--card-bg": "#111111F7",
      "--card-fg": "#F5F5F5",
      "--card-muted": "#A3A3A3",
      "--card-width": "220px",
      "--card-radius": "10px",
      "--card-x": "0px",
      "--card-y": "0px",
    });
    const open = themeToCss({
      ...defaultState,
      scale: 1.5,
      card: { x: 4, y: 60, width: 420, height: 150, side: "below" },
    });
    expect(open["--card-x"]).toBe("4px");
    expect(open["--card-y"]).toBe("60px");
    expect(open["--card-width"]).toBe("420px");
    expect(open["--ring-width"]).toBe("4.5px");
  });

  it("multiplica as medidas da pílula e da fonte pela escala", () => {
    const state: NotchState = {
      ...defaultState,
      scale: 1.5,
      pill: { x: 10, y: 10, width: 300, height: 54, radius: 27 },
    };
    const vars = themeToCss(state);
    expect(vars["--notch-width"]).toBe("300px");
    expect(vars["--notch-height"]).toBe("54px");
    expect(vars["--notch-radius"]).toBe("27px");
    expect(vars["--notch-font-size"]).toBe("19.5px");
    // Borda, sombra e margem não mudam com a escala (contrato).
    expect(vars["--notch-border-width"]).toBe("1px");
    expect(vars["--notch-margin"]).toBe("10px");
  });

  it("sem sombra e sem ícone usa none", () => {
    const state: NotchState = {
      ...defaultState,
      theme: { ...defaultState.theme, shadow: null, showIcon: false },
    };
    const vars = themeToCss(state);
    expect(vars["--notch-shadow"]).toBe("none");
    expect(vars["--notch-icon-display"]).toBe("none");
  });

  it("limpa caracteres perigosos do nome da fonte", () => {
    const state: NotchState = {
      ...defaultState,
      theme: {
        ...defaultState.theme,
        font: { family: 'X"; color: red; {', size: 13, weight: 600 },
      },
    };
    expect(themeToCss(state)["--notch-font-family"]).toBe(
      '"X color: red", "Segoe UI", sans-serif',
    );
  });

  it("nenhuma variável fica sem valor", () => {
    for (const value of Object.values(themeToCss(defaultState))) {
      expect(value).not.toBe("");
      expect(value).not.toContain("undefined");
      expect(value).not.toContain("NaN");
    }
  });

  it("aplica as variáveis no elemento", () => {
    const el = document.createElement("div");
    applyCssVars(themeToCss(defaultState), el);
    expect(el.style.getPropertyValue("--notch-bg")).toBe("#111111F2");
  });
  it("card não fica mais largo que a janela fechada; aberto, usa a largura decidida pelo Rust", () => {
    const narrow = {
      ...defaultState,
      theme: {
        ...defaultState.theme,
        usage: {
          ...defaultState.theme.usage,
          card: { ...defaultState.theme.usage.card, width: 150 },
        },
      },
    };
    expect(themeToCss(narrow)["--card-width"]).toBe("120px");
    const open = {
      ...defaultState,
      card: { x: 4, y: 52, width: 190, height: 160, side: "below" as const },
    };
    expect(themeToCss(open)).toMatchObject({
      "--card-width": "190px",
      "--card-x": "4px",
      "--card-y": "52px",
    });
  });
  it("Cartão: variáveis das linhas; a linha de 34 px cabe o anel com o da semana (spec 015)", () => {
    const card = { ...defaultState, shape: "card" as const, rows: 2, scale: 1.5 };
    const vars = themeToCss(card);
    expect(vars["--notch-card-row-height"]).toBe("51px");
    expect(vars["--notch-card-padding"]).toBe("12px");
    expect(vars["--notch-card-radius"]).toBe("18px");
    // Anel e ícone iguais em todas as formas: vêm da altura do tema (spec 015).
    expect(vars["--ring-size"]).toBe(`${Math.round(36 * 1.5 * 0.6)}px`);
    expect(vars["--notch-logo-size"]).toBe(`${Math.round(Math.round(36 * 1.5 * 0.6) / 2)}px`);
    for (const shape of ["pill", "drop", "punch", "split", "liquid"] as const) {
      expect(themeToCss({ ...card, shape })["--ring-size"]).toBe(vars["--ring-size"]);
    }
    // E cabe na linha, mesmo com o anel da semana por fora (46/36).
    expect(parseFloat(vars["--ring-size"]) * 46 / 36).toBeLessThanOrEqual(parseFloat(vars["--notch-card-row-height"]));
  });

  it("card de detalhes fechado: no máximo a largura da janela fechada (spec 006, R8)", () => {
    const narrow = { ...defaultState, windowSize: { width: 220, height: 56 } };
    expect(themeToCss(narrow)["--card-width"]).toBe("220px");
    const wide = { ...defaultState, windowSize: { width: 400, height: 56 } };
    expect(themeToCss(wide)["--card-width"]).toBe("224px");
  });

  it("card de detalhes 20% menor que o notch, sem mudar o notch (pedido de 01/01/2027)", () => {
    const state = { ...defaultState, scale: 1.15, windowSize: { width: 800, height: 56 } };
    const vars = themeToCss(state);
    const font = defaultState.theme.font.size;
    const { width } = defaultState.theme.usage.card;
    const ring = defaultState.theme.usage.ringWidth;
    const px = (v: number) => `${v}px`;
    expect(CARD_SIZE).toBe(0.8);
    expect(vars["--card-width"]).toBe(px(Math.round(width * 1.15 * CARD_SIZE)));
    expect(vars["--card-font-size"]).toBe(px(Math.round(font * 1.15 * CARD_SIZE * 0.92)));
    expect(vars["--card-title-size"]).toBe(px(Math.round(font * 1.15 * CARD_SIZE)));
    expect(vars["--card-padding"]).toBe(px(Math.round(12 * 1.15 * CARD_SIZE)));
    expect(parseFloat(vars["--card-bar-width"])).toBeCloseTo(ring * 1.15 * CARD_SIZE);
    // O notch continua do tamanho da escala.
    expect(parseFloat(vars["--notch-font-size"])).toBeCloseTo(font * 1.15);
    expect(parseFloat(vars["--ring-width"])).toBeCloseTo(ring * 1.15);
  });
});

describe("sombra das formas com partes (spec 010)", () => {
  it("sem sombra no tema, o Líquido recebe um drop-shadow vazio, não none", async () => {
    const { defaultState } = await import("./fixtures");
    const { themeToCss } = await import("./themeToCss");
    const none = themeToCss({ ...defaultState, theme: { ...defaultState.theme, shadow: null } });
    expect(none["--notch-parts-shadow"]).toBe("drop-shadow(0 0 0 transparent)");
    expect(themeToCss(defaultState)["--notch-parts-shadow"]).toMatch(/^drop-shadow\(/);
  });
});
