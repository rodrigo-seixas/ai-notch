// Spec 018: o Copilot no notch, no card e nas Configurações.
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { DEFAULT_NOTCH_ORDER, Notch, notchProviders } from "./Notch";
import { UsageCard } from "./UsageCard";
import { NOW, copilotSnapshot, okSnapshot } from "./fixtures";
import { mergeSnapshot, type ProviderSnapshot } from "./provider";
import { cliInNotch, footerText, settingsLine } from "./usageText";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

const copilot = (patch: Partial<ProviderSnapshot>): ProviderSnapshot => ({ ...copilotSnapshot, ...patch });

describe("anel do Copilot (história 1)", () => {
  it("entra no notch por padrão, depois das outras IAs, com o ícone oficial", () => {
    expect(DEFAULT_NOTCH_ORDER).toEqual(["claude", "codex", "grok", "copilot", "gemini"]);
    const merged = mergeSnapshot([copilotSnapshot], okSnapshot);
    expect(merged.map((s) => s.provider)).toEqual(["claude", "copilot"]);
    expect(notchProviders(merged)).toEqual(["claude", "copilot"]);
    const el = render(<Notch snapshots={merged} />);
    const ring = [...el.querySelectorAll(".ring")].find((r) => r.querySelector('[data-logo="copilot"]'))!;
    expect(ring).toBeDefined();
    expect(ring.getAttribute("aria-label")).toContain("Copilot, Chat: 30% usado");
  });

  it("no Free, o chat vai no anel e as sugestões no anel fino de fora (escolha do Rodrigo)", () => {
    const el = render(<Notch snapshots={[copilotSnapshot]} />);
    const ring = el.querySelector(".ring")!;
    expect(ring.querySelector(".ring__outer")).not.toBeNull();
    expect(ring.getAttribute("aria-label")).toContain("Sugestões de código: 10%");
  });

  it("o card lista as duas cotas e, sem data, diz que reinicia no mês que vem", () => {
    const el = render(<UsageCard snapshot={copilotSnapshot} now={NOW} warningAt={75} criticalAt={90} hidden={false} />);
    expect(el.textContent).toContain("Copilot");
    expect(el.textContent).toContain("Chat");
    expect(el.textContent).toContain("Sugestões de código");
    expect(el.textContent).toContain("reinicia no mês que vem");
    expect(el.textContent).not.toContain("reinício não informado");
  });

  it("não instalado, sem medição ou erro sem leitura não ocupa espaço nem mostra 0%", () => {
    for (const patch of [
      { status: "none" as const, noneReason: "notInstalled" as const, ring: null, outerRing: null, windows: [] },
      { status: "none" as const, noneReason: "nothingMeasured" as const, ring: null, outerRing: null, windows: [] },
      { status: "error" as const, ring: null, outerRing: null, fetchedAt: null },
    ]) {
      const s = copilot(patch);
      expect(cliInNotch(s)).toBe(false);
      expect(notchProviders([okSnapshot, s])).toEqual(["claude"]);
      const el = render(<Notch snapshots={[okSnapshot, s]} />);
      expect(el.textContent).not.toContain("0%");
    }
  });
});

describe("quando o dado do Copilot não é confiável (história 2)", () => {
  it("login pendente: só o \"!\" no notch e o card diz como entrar", () => {
    const s = copilot({ status: "needsAuth", ring: null, outerRing: null, windows: [], fetchedAt: null });
    const el = render(<Notch snapshots={[okSnapshot, s]} />);
    const status = [...el.querySelectorAll(".notch__status")].find((n) => n.querySelector('[data-logo="copilot"]'))!;
    expect(status.textContent).toBe("!");
    expect(status.getAttribute("aria-label")).toBe("Login do Copilot necessário");
    expect(footerText(s, NOW)).toContain("/login");
  });

  it("sem login (o Rust manda notConnected): \"!\" até sumir, e o card diz como entrar", () => {
    const off = copilot({ status: "none", noneReason: "notConnected", ring: null, outerRing: null, windows: [], fetchedAt: null });
    expect(notchProviders([okSnapshot, off])).toEqual(["claude", "copilot"]);
    expect(notchProviders([okSnapshot, { ...off, hidden: true }])).toEqual(["claude"]);
    expect(footerText(off, NOW)).toBe("Entre no Copilot (rode copilot no terminal e use /login) para ver seu consumo aqui.");
  });

  it("textos de não instalado e sem medição", () => {
    expect(footerText(copilot({ status: "none", noneReason: "notInstalled", ring: null, windows: [] }), NOW)).toBe(
      "Copilot: não instalado. Instale o Copilot CLI para ver o consumo aqui.",
    );
    expect(footerText(copilot({ status: "none", noneReason: "nothingMeasured", ring: null, windows: [] }), NOW)).toBe(
      "O Copilot não informou nenhuma cota com limite para esta conta.",
    );
  });

  it("linha das Configurações segue as outras IAs lidas por CLI (história 3)", () => {
    expect(settingsLine(copilotSnapshot, NOW)).toMatch(/^Copilot: conectado, lido há/);
    expect(settingsLine(copilot({ status: "needsAuth", ring: null, windows: [] }), NOW)).toContain("login necessário");
  });
});
