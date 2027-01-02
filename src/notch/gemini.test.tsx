// Spec 019: o Gemini (Antigravity) no notch, no card e nas Configurações.
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { DEFAULT_NOTCH_ORDER, Notch, notchProviders } from "./Notch";
import { UsageCard } from "./UsageCard";
import { NOW, codexSnapshot, copilotSnapshot, geminiSnapshot, grokSnapshot, okSnapshot } from "./fixtures";
import { PROVIDER_LOGOS } from "./providerLogos";
import { mergeSnapshot, type ProviderSnapshot } from "./provider";
import { cliInNotch, footerText, settingsLine } from "./usageText";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

const gemini = (patch: Partial<ProviderSnapshot>): ProviderSnapshot => ({ ...geminiSnapshot, ...patch });

describe("anel do Gemini (história 1)", () => {
  it("entra no notch por padrão, no fim, com o ícone oficial", () => {
    expect(DEFAULT_NOTCH_ORDER.at(-1)).toBe("gemini");
    expect(PROVIDER_LOGOS.gemini.paths.length).toBeGreaterThan(0);
    const merged = mergeSnapshot([geminiSnapshot], okSnapshot);
    expect(notchProviders(merged)).toEqual(["claude", "gemini"]);
    const el = render(<Notch snapshots={merged} />);
    const ring = [...el.querySelectorAll(".ring")].find((r) => r.querySelector('[data-logo="gemini"]'))!;
    expect(ring).toBeDefined();
    expect(ring.getAttribute("aria-label")).toContain("Gemini, Semana: 4% usado");
    // Free: só a semana, sem anel de fora.
    expect(ring.querySelector(".ring__outer")).toBeNull();
  });

  it("o card mostra a semana com o reinício", () => {
    const el = render(<UsageCard snapshot={geminiSnapshot} now={NOW} warningAt={75} criticalAt={90} hidden={false} />);
    expect(el.textContent).toContain("Gemini");
    expect(el.textContent).toContain("Semana");
    expect(el.textContent).toContain("reinicia");
    expect(el.textContent).not.toContain("mês que vem");
  });

  it("planos pagos: 5 horas no anel, a semana no anel de fora e as duas no card", () => {
    const pro = gemini({
      ring: { label: "5 h", percent: 42, expired: false },
      outerRing: { label: "Semana", percent: 20, expired: false },
      windows: [
        { id: "five_hour", label: "5 h", percent: 42, resetsAt: NOW + 60 * 60_000, expired: false },
        { id: "seven_day", label: "Semana", percent: 20, resetsAt: NOW + 5 * 24 * 60 * 60_000, expired: false },
      ],
    });
    const ring = render(<Notch snapshots={[pro]} />).querySelector(".ring")!;
    expect(ring.querySelector(".ring__outer")).not.toBeNull();
    expect(ring.getAttribute("aria-label")).toContain("Gemini, 5 h: 42% usado");
    const card = render(<UsageCard snapshot={pro} now={NOW} warningAt={75} criticalAt={90} hidden={false} />);
    expect(card.textContent).toContain("5 h");
    expect(card.textContent).toContain("Semana");
  });

  it("não instalado, sem medição ou erro sem leitura não ocupa espaço nem mostra 0%", () => {
    for (const patch of [
      { status: "none" as const, noneReason: "notInstalled" as const, ring: null, windows: [] },
      { status: "none" as const, noneReason: "nothingMeasured" as const, ring: null, windows: [] },
      { status: "error" as const, ring: null, fetchedAt: null },
    ]) {
      const s = gemini(patch);
      expect(cliInNotch(s)).toBe(false);
      expect(notchProviders([okSnapshot, s])).toEqual(["claude"]);
      const el = render(<Notch snapshots={[okSnapshot, s]} />);
      expect(el.textContent).not.toContain("0%");
    }
  });
});

describe("quando o dado do Gemini não é confiável (história 2)", () => {
  it("login vencido: só o \"!\" no notch e o card diz para rodar agy", () => {
    const s = gemini({ status: "needsAuth", ring: null, windows: [], fetchedAt: null });
    const el = render(<Notch snapshots={[okSnapshot, s]} />);
    const status = [...el.querySelectorAll(".notch__status")].find((n) => n.querySelector('[data-logo="gemini"]'))!;
    expect(status.textContent).toBe("!");
    expect(status.getAttribute("aria-label")).toBe("Login do Gemini necessário");
    expect(footerText(s, NOW)).toContain("agy");
  });

  it("sem login (notConnected): \"!\" até sumir, e o card diz como entrar", () => {
    const off = gemini({ status: "none", noneReason: "notConnected", ring: null, windows: [], fetchedAt: null });
    expect(notchProviders([okSnapshot, off])).toEqual(["claude", "gemini"]);
    expect(notchProviders([okSnapshot, { ...off, hidden: true }])).toEqual(["claude"]);
    expect(footerText(off, NOW)).toBe("Entre no Gemini (rode agy no terminal e faça o login) para ver seu consumo aqui.");
  });

  it("textos de não instalado e sem medição", () => {
    expect(footerText(gemini({ status: "none", noneReason: "notInstalled", ring: null, windows: [] }), NOW)).toBe(
      "Gemini: não instalado. Instale o Antigravity CLI (agy) para ver o consumo aqui.",
    );
    expect(footerText(gemini({ status: "none", noneReason: "nothingMeasured", ring: null, windows: [] }), NOW)).toBe(
      "O Antigravity não informou nenhuma cota do Gemini para esta conta.",
    );
  });

  it("linha das Configurações segue as outras IAs lidas por CLI (história 3)", () => {
    expect(settingsLine(geminiSnapshot, NOW)).toMatch(/^Gemini: conectado, lido há/);
  });
});

describe("cinco IAs no notch (FR-010)", () => {
  const five = [okSnapshot, codexSnapshot, grokSnapshot, copilotSnapshot, geminiSnapshot];
  it("todas aparecem em todas as formas, sem +N", () => {
    for (const shape of ["pill", "drop", "split", "punch", "liquid"] as const) {
      const parts = shape === "pill" || shape === "drop" ? undefined : { width: 600, gap: 12, scale: 1 };
      const el = render(<Notch shape={shape} snapshots={five} parts={parts} />);
      const logos = [...el.querySelectorAll("[data-logo]")].map((n) => n.getAttribute("data-logo"));
      for (const id of ["claude", "codex", "grok", "copilot", "gemini"]) {
        expect(logos, `${shape}: ${id}`).toContain(id);
      }
      expect(el.textContent).not.toMatch(/\+\d/);
    }
  });

  it("o Cartão tem uma linha para cada uma", () => {
    const el = render(<Notch shape="card" snapshots={five} now={NOW} />);
    expect(el.querySelectorAll(".notch__row")).toHaveLength(5);
  });
});
