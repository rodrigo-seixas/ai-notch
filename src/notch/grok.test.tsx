// Spec 012: o Grok no notch, no card e nas Configurações.
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Notch, notchProviders } from "./Notch";
import { UsageCard } from "./UsageCard";
import { NOW, codexSnapshot, grokSnapshot, okSnapshot } from "./fixtures";
import { PROVIDER_ORDER, mergeSnapshot, type ProviderSnapshot } from "./provider";
import { cliInNotch, footerText, notchText, settingsLine } from "./usageText";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

const grok = (patch: Partial<ProviderSnapshot>): ProviderSnapshot => ({ ...grokSnapshot, ...patch });
const MIN = 60_000;

describe("anel do Grok (história 1)", () => {
  it("terceiro anel, depois do Claude e do Codex, com o ícone oficial", () => {
    const el = render(<Notch snapshots={[grokSnapshot, codexSnapshot, okSnapshot]} />);
    const rings = [...el.querySelectorAll(".ring")];
    expect(rings).toHaveLength(3);
    expect(rings[2].getAttribute("aria-label")).toBe("Grok, Semana: 40% usado");
    expect(rings[2].querySelector('[data-logo="grok"]')).not.toBeNull();
  });

  it("sozinho no notch, o anel ainda diz que é o Grok", () => {
    const el = render(<Notch snapshots={[grokSnapshot]} />);
    expect(el.querySelector(".ring")!.getAttribute("aria-label")).toBe("Grok, Semana: 40% usado");
  });

  it("a ordem é Claude, Codex, Grok, Copilot e Gemini", () => {
    expect(PROVIDER_ORDER).toEqual(["claude", "codex", "grok", "copilot", "gemini"]);
    const merged = mergeSnapshot(mergeSnapshot([grokSnapshot], okSnapshot), codexSnapshot);
    expect(merged.map((s) => s.provider)).toEqual(["claude", "codex", "grok"]);
  });

  it("não instalado, sem medição ou erro sem leitura não ocupa espaço nem mostra 0%", () => {
    for (const patch of [
      { status: "none" as const, noneReason: "notInstalled" as const, ring: null, windows: [] },
      { status: "none" as const, noneReason: "nothingMeasured" as const, ring: null, windows: [] },
      { status: "error" as const, ring: null, fetchedAt: null },
    ]) {
      const s = grok(patch);
      expect(cliInNotch(s)).toBe(false);
      expect(notchProviders([okSnapshot, s])).toEqual(["claude"]);
      const el = render(<Notch snapshots={[okSnapshot, s]} />);
      expect(el.textContent).not.toContain("Grok");
      expect(el.textContent).not.toContain("0%");
    }
  });

  it("o card mostra Semana, o percentual, o reinício e o plano", () => {
    const el = render(<UsageCard snapshot={grokSnapshot} now={NOW} warningAt={75} criticalAt={90} hidden={false} />);
    expect(el.textContent).toContain("Grok");
    expect(el.textContent).toContain("Semana");
    expect(el.textContent).toContain("40%");
    expect(el.textContent).toContain("reinicia");
    expect(el.textContent).toContain("Plano SuperGrok");
  });
});

describe("estados do Grok (história 2)", () => {
  it("sem login aparece como ! até o Rust esconder", () => {
    const off = grok({ status: "none", noneReason: "notConnected", ring: null, windows: [], fetchedAt: null });
    expect(notchProviders([okSnapshot, off])).toEqual(["claude", "grok"]);
    expect(notchProviders([okSnapshot, { ...off, hidden: true }])).toEqual(["claude"]);
  });

  it("textos de cada estado, sem nunca falar em 0%", () => {
    expect(footerText(grokSnapshot, NOW)).toBe("Lido há 1 min");
    expect(footerText(grok({ status: "stale", fetchedAt: NOW - 20 * MIN }), NOW)).toBe(
      "Dado de 20 min atrás: não consegui atualizar",
    );
    expect(footerText(grok({ status: "needsAuth", fetchedAt: null }), NOW)).toBe(
      "Entre no Grok (grok login no terminal) para ver seu consumo aqui.",
    );
    expect(footerText(grok({ status: "needsAuth" }), NOW)).toBe(
      "Lido há 1 min. Rode grok login no terminal para atualizar.",
    );
    expect(footerText(grok({ status: "backoff", retryAt: null }), NOW)).toBe("O Grok pediu para esperar.");
    expect(footerText(grok({ status: "error", nextAttemptAt: NOW + 5 * MIN }), NOW)).toBe(
      "Não consegui ler o consumo do Grok. Nova tentativa em 5 min.",
    );
    expect(footerText(grok({ status: "none", noneReason: "notInstalled" }), NOW)).toBe(
      "Grok: não instalado. Instale o Grok Build para ver o consumo aqui.",
    );
    expect(footerText(grok({ status: "none", noneReason: "nothingMeasured" }), NOW)).toBe(
      "O Grok não informou um percentual de uso para esta conta.",
    );
    expect(notchText(grok({ status: "backoff", ring: null }))).toBe("Grok aguardando");
    expect(notchText(grok({ status: "needsAuth", ring: null }))).toBe("Grok");
  });
});

describe("Grok nas Configurações (história 3)", () => {
  it("linha de cada estado", () => {
    const starting = grok({ status: "none", noneReason: null, ring: null, windows: [], fetchedAt: null });
    expect(settingsLine(starting, NOW)).toBe("Grok: lendo...");
    expect(settingsLine(grokSnapshot, NOW)).toBe("Grok: conectado, lido há 1 min");
    expect(settingsLine(grok({ status: "needsAuth", fetchedAt: null }), NOW)).toBe("Grok: login necessário");
    expect(settingsLine(grok({ status: "none", noneReason: "notInstalled" }), NOW)).toBe("Grok: não instalado");
  });
});
