import { describe, expect, it } from "vitest";
import { takeSnapshot, undoSteps, type Snapshot } from "./snapshot";
import type { SettingsView } from "./types";

const start: Snapshot = {
  visible: true,
  mode: "always",
  shape: "pill",
  weekRing: "solid",
  effect: "fade",
  restOpacityPercent: 100,
  scale: 1,
  autostart: true,
  autoUpdate: true,
  hideInFullscreen: true,
  shortcut: null,
  notchProviders: [
    { id: "claude", shown: true },
    { id: "codex", shown: true },
    { id: "grok", shown: true },
  ],
};

describe("retrato e Cancelar (spec 008, research.md R1)", () => {
  it("sem mudança, nenhum passo", () => {
    expect(undoSteps(start, { ...start })).toEqual([]);
  });

  it.each([
    ["visible", { visible: false }, { kind: "visible", value: true }],
    ["mode", { mode: "hover" }, { kind: "mode", value: "always" }],
    ["shape", { shape: "drop" }, { kind: "shape", value: "pill" }],
    ["weekRing", { weekRing: "dotted" }, { kind: "weekRing", value: "solid" }],
    ["effect", { effect: "zoom" }, { kind: "effect", value: "fade" }],
    ["opacity", { restOpacityPercent: 40 }, { kind: "opacity", value: 100 }],
    ["scale", { scale: 1.37 }, { kind: "scale", value: 1 }],
    ["autostart", { autostart: false }, { kind: "autostart", value: true }],
    ["autoUpdate", { autoUpdate: false }, { kind: "autoUpdate", value: true }],
    ["hideInFullscreen", { hideInFullscreen: false }, { kind: "hideInFullscreen", value: true }],
    ["shortcut", { shortcut: "Ctrl+Alt+N" }, { kind: "shortcut", value: null }],
  ] as const)("%s sozinho", (_, change, step) => {
    expect(undoSteps(start, { ...start, ...change })).toEqual([step]);
  });

  it("todas juntas, na ordem: visível, modo, forma, anel da semana, efeito, opacidade, tamanho, Windows, atualização, tela cheia, atalho", () => {
    const changed: Snapshot = {
      visible: false,
      mode: "hover",
      shape: "card",
      weekRing: "dotted",
      effect: "blur",
      restOpacityPercent: 30,
      scale: 0.5,
      autostart: false,
      autoUpdate: false,
      hideInFullscreen: false,
      shortcut: "Ctrl+Alt+K",
      notchProviders: [{ id: "grok", shown: true }],
    };
    expect(undoSteps(start, changed).map((s) => s.kind)).toEqual([
      "visible",
      "mode",
      "shape",
      "weekRing",
      "effect",
      "opacity",
      "scale",
      "autostart",
      "autoUpdate",
      "hideInFullscreen",
      "shortcut",
      "notchProviders",
    ]);
  });

  it("o que muda por fora (atualização, provedores, avisos) não entra no retrato", () => {
    const view = {
      notchProviders: [],
      version: "0.9.0",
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
        shapes: [],
        shapeHint: false,
        weekRing: "solid",
      },
    } as SettingsView;
    const later = {
      ...view,
      update: { label: "Atualizar para v1.0.0", enabled: true },
      warnings: ["x"],
      providers: [{ provider: "claude" }],
    } as SettingsView;
    expect(undoSteps(takeSnapshot(view), takeSnapshot(later))).toEqual([]);
  });

  it("diferença mínima de arredondamento no tamanho não conta", () => {
    expect(undoSteps(start, { ...start, scale: 1 + 1e-9 })).toEqual([]);
  });
});
