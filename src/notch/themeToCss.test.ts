import { describe, expect, it } from "vitest";
import { applyCssVars, themeToCss } from "./themeToCss";
import { defaultState } from "./fixtures";
import type { NotchState } from "./types";

describe("themeToCss", () => {
  it("converte cada campo na variável do contrato", () => {
    expect(themeToCss(defaultState)).toEqual({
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
      theme: { ...defaultState.theme, font: { family: 'X"; color: red; {', size: 13, weight: 600 } },
    };
    expect(themeToCss(state)["--notch-font-family"]).toBe('"X color: red", "Segoe UI", sans-serif');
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
});
