// Estado de exemplo para os testes: o tema padrão até a v0.5.0 (200×36), medidas fixas dos testes.
import type { NotchState } from "./types";
import type { ProviderSnapshot } from "./provider";

export const defaultState: NotchState = {
  theme: {
    formatVersion: 1,
    id: "padrao",
    name: "Padrão",
    shape: "pill",
    shapes: {
      card: { width: 280, rowHeight: 34, padding: 8, cornerRadius: 12 },
      drop: { width: 96, widthTwo: 152, height: 40, shoulderRadius: 10 },
      punch: { size: 64, gap: 12 },
      split: { size: 104, gap: 12 },
      liquid: { size: 96, gap: 6 },
    },
    size: { width: 200, height: 36 },
    cornerRadius: 18,
    colors: { background: "#111111F2", text: "#F5F5F5", border: "#FFFFFF1A" },
    borderWidth: 1,
    shadow: { x: 0, y: 2, blur: 8, color: "#00000059" },
    font: { family: "Segoe UI Variable", size: 13, weight: 600 },
    opacity: 1,
    showIcon: true,
    usage: {
      colors: { normal: "#4ADE80", warning: "#FBBF24", critical: "#F87171", track: "#FFFFFF26" },
      staleOpacity: 0.45,
      warningAt: 70,
      criticalAt: 90,
      ringWidth: 3,
      card: { background: "#111111F7", text: "#F5F5F5", muted: "#A3A3A3", width: 280, cornerRadius: 12 },
    },
  },
  scale: 1,
  windowSize: { width: 220, height: 56 },
  pill: { x: 10, y: 10, width: 200, height: 36, radius: 18 },
  margin: 10,
  shape: "pill",
  rows: 1,
  weekRing: "solid",
  providers: ["claude", "codex", "grok"],
  card: null,
  visibility: {
    mode: "always",
    edge: "free",
    effect: "fade",
    effectMs: 180,
    restOpacity: 1,
    revealDelayMs: 150,
    hideDelayMs: 600,
    stripThickness: 6,
    stripLength: 0.5,
    stripColor: "#000000B3",
    stripBorderColor: "#FFFFFF66",
  },
  revealed: true,
};

// Modo escondido, ainda só o traço (spec 004).
export const hiddenState: NotchState = {
  ...defaultState,
  visibility: { ...defaultState.visibility, mode: "hover", edge: "top" },
  revealed: false,
};

// Retrato de exemplo (spec 003): 37% na janela de 5 horas, lido há 3 min.
export const NOW = Date.UTC(2026, 11, 27, 15, 0, 0);
const MIN = 60_000;

export const okSnapshot: ProviderSnapshot = {
  provider: "claude",
  status: "ok",
  noneReason: null,
  ring: { label: "Sessão atual (5 h)", percent: 37, expired: false },
  windows: [
    { id: "five_hour", label: "Sessão atual (5 h)", percent: 37, resetsAt: NOW + 135 * MIN, expired: false },
    { id: "seven_day", label: "Semana", percent: 12, resetsAt: NOW + 3 * 24 * 60 * MIN, expired: false },
  ],
  plan: "Plano Max",
  fetchedAt: NOW - 3 * MIN,
  retryAt: null,
  nextAttemptAt: NOW + 2 * MIN,
};

// Codex no plano Free (spec 005): 51% no mês, lido há 1 min.
export const codexSnapshot: ProviderSnapshot = {
  provider: "codex",
  status: "ok",
  noneReason: null,
  ring: { label: "Mês", percent: 51, expired: false },
  windows: [
    { id: "primary", label: "Mês", percent: 51, resetsAt: NOW + 8 * 24 * 60 * MIN, expired: false },
  ],
  plan: "Plano Free",
  fetchedAt: NOW - MIN,
  retryAt: null,
  nextAttemptAt: NOW + 4 * MIN,
};

/** Grok com a cota semanal (spec 012): valores sintéticos. */
export const grokSnapshot: ProviderSnapshot = {
  provider: "grok",
  status: "ok",
  noneReason: null,
  ring: { label: "Semana", percent: 40, expired: false },
  windows: [
    { id: "period", label: "Semana", percent: 40, resetsAt: NOW + 3 * 24 * 60 * MIN, expired: false },
  ],
  plan: "Plano SuperGrok",
  fetchedAt: NOW - MIN,
  retryAt: null,
  nextAttemptAt: NOW + 4 * MIN,
};

/** Copilot Free (spec 018): chat no anel, sugestões de código no anel de
 * fora, sem data de reinício (o CLI não informa no Free). Valores sintéticos. */
export const copilotSnapshot: ProviderSnapshot = {
  provider: "copilot",
  status: "ok",
  noneReason: null,
  ring: { label: "Chat", percent: 30, expired: false },
  outerRing: { label: "Sugestões de código", percent: 10, expired: false },
  windows: [
    { id: "chat", label: "Chat", percent: 30, resetsAt: null, expired: false },
    { id: "completions", label: "Sugestões de código", percent: 10, resetsAt: null, expired: false },
  ],
  plan: null,
  fetchedAt: NOW - MIN,
  retryAt: null,
  nextAttemptAt: NOW + 4 * MIN,
};

/** Gemini Free pelo Antigravity (spec 019): só a semana, sem anel de fora.
 * Valores sintéticos. */
export const geminiSnapshot: ProviderSnapshot = {
  provider: "gemini",
  status: "ok",
  noneReason: null,
  ring: { label: "Semana", percent: 4, expired: false },
  outerRing: null,
  windows: [{ id: "seven_day", label: "Semana", percent: 4, resetsAt: NOW + 6 * 24 * 60 * MIN, expired: false }],
  plan: null,
  fetchedAt: NOW - MIN,
  retryAt: null,
  nextAttemptAt: NOW + 4 * MIN,
};
