// Spec 005: o Codex no notch, no card e nas Configurações.
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Notch, notchProviders } from "./Notch";
import { UsageCard } from "./UsageCard";
import { NOW, codexSnapshot, okSnapshot } from "./fixtures";
import { mergeSnapshot, type ProviderSnapshot } from "./provider";
import { cliInNotch, footerText, settingsLine } from "./usageText";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

const codex = (patch: Partial<ProviderSnapshot>): ProviderSnapshot => ({
  ...codexSnapshot,
  ...patch,
});
const starting = (provider: "claude" | "codex"): ProviderSnapshot => ({
  ...okSnapshot,
  provider,
  status: "none",
  noneReason: null,
  ring: null,
  windows: [],
  plan: null,
  fetchedAt: null,
  nextAttemptAt: null,
});

describe("segundo anel (história 1)", () => {
  it("Claude e depois Codex, cada um com o próprio ícone oficial e nome (spec 010)", () => {
    const el = render(<Notch snapshots={[codexSnapshot, okSnapshot]} />);
    const rings = [...el.querySelectorAll(".ring")];
    expect(rings).toHaveLength(2);
    expect(rings[0].getAttribute("aria-label")).toBe("Claude, Sessão atual (5 h): 37% usado");
    expect(rings[1].getAttribute("aria-label")).toBe("Codex, Mês: 51% usado");
    expect(rings[0].querySelector('[data-logo="claude"]')).not.toBeNull();
    expect(rings[1].querySelector('[data-logo="codex"]')).not.toBeNull();
    expect(rings[1].querySelector(".provider-logo")!.getAttribute("aria-hidden")).toBe("true");
    // Degradê do Codex com id próprio, referenciado pelo desenho.
    const grad = rings[1].querySelector("linearGradient")!.id;
    expect(rings[1].querySelector(".provider-logo path")!.getAttribute("fill")).toBe(`url(#${grad})`);
  });

  it("Codex não instalado, sem medição ou com erro sem leitura não ocupa espaço", () => {
    for (const patch of [
      { status: "none" as const, noneReason: "notInstalled" as const, ring: null },
      { status: "none" as const, noneReason: "nothingMeasured" as const, ring: null },
      { status: "error" as const, ring: null },
    ]) {
      const el = render(<Notch snapshots={[okSnapshot, codex(patch)]} />);
      expect(el.querySelectorAll(".ring")).toHaveLength(1);
      expect(el.textContent).not.toContain("Codex");
      expect(el.textContent).not.toContain("0%");
    }
  });

  it("sem Codex, o notch do Claude fica igual ao da v0.3.1", () => {
    const only = render(<Notch snapshots={[okSnapshot]} />);
    // Rótulo sem o nome do provedor, como na v0.3.1; o ícone oficial agora
    // aparece mesmo sozinho (spec 010, proposta validada pelo Rodrigo no teste).
    expect(only.querySelector('[data-logo="claude"]')).not.toBeNull();
    expect(only.querySelector(".ring")!.getAttribute("aria-label")).toBe(
      "Sessão atual (5 h): 37% usado",
    );
    const withCodexMissing = render(
      <Notch snapshots={[okSnapshot, codex({ status: "none", noneReason: "notInstalled", ring: null })]} />,
    );
    expect(withCodexMissing.innerHTML).toBe(only.innerHTML);
  });

  it("Codex a 75% usa a faixa de atenção do tema", () => {
    const el = render(
      <Notch snapshots={[okSnapshot, codex({ ring: { label: "Mês", percent: 75, expired: false } })]} />,
    );
    expect(el.querySelectorAll(".ring")[1].classList.contains("ring--warning")).toBe(true);
  });

  it("só o Codex lido: mostra o anel dele, sem o nome do app", () => {
    const el = render(<Notch snapshots={[starting("claude"), codexSnapshot]} />);
    expect(el.textContent).not.toContain("AI Notch");
    expect(el.querySelectorAll(".ring")).toHaveLength(1);
    expect(render(<Notch snapshots={[starting("claude"), starting("codex")]} />).textContent).toBe(
      "AI Notch",
    );
  });

  it("login do Codex pendente: alerta com nome próprio, com e sem leitura", () => {
    const withReading = render(<Notch snapshots={[okSnapshot, codex({ status: "needsAuth" })]} />);
    const alerts = [...withReading.querySelectorAll(".notch__alert")];
    expect(alerts.map((a) => a.getAttribute("aria-label"))).toEqual(["Login do Codex necessário"]);
    expect(withReading.querySelectorAll(".ring--dimmed")).toHaveLength(1);
    const without = render(
      <Notch snapshots={[okSnapshot, codex({ status: "needsAuth", ring: null, windows: [] })]} />,
    );
    // Spec 017: sem leitura, só o ícone e o "!"; o rótulo diz o estado.
    const status = without.querySelector('[data-provider="codex"] .notch__status, .notch__status')!;
    expect(status.textContent).toBe("!");
    expect(status.getAttribute("aria-label")).toBe("Login do Codex necessário");
    expect(without.textContent).not.toContain("0%");
  });
});

describe("card do Codex (história 3)", () => {
  const card = (snapshot: ProviderSnapshot) =>
    render(<UsageCard snapshot={snapshot} now={NOW} warningAt={70} criticalAt={90} hidden={false} />);

  it("só o Codex, com título, janela e plano", () => {
    const el = card(codexSnapshot);
    expect(el.querySelector(".usage-card")!.getAttribute("aria-label")).toBe("Consumo do Codex");
    const sections = el.querySelectorAll(".usage-card__provider");
    expect(sections).toHaveLength(1);
    const title = sections[0].querySelector("h2")!;
    expect(title.textContent).toBe("Codex");
    expect(sections[0].getAttribute("aria-labelledby")).toBe(title.id);
    expect(el.querySelector("[role=progressbar]")!.getAttribute("aria-label")).toBe("Mês");
    expect(el.textContent).toContain("51%");
    expect(el.textContent).toContain("Plano Free");
    expect(el.textContent).not.toContain("Claude");
  });

  it("só o Claude: card igual ao da v0.3.1", () => {
    const el = card(okSnapshot);
    expect(el.querySelector(".usage-card")!.getAttribute("aria-label")).toBe("Consumo do Claude");
    expect(el.querySelector("[role=progressbar]")!.getAttribute("aria-label")).toBe(
      "Sessão atual (5 h)",
    );
  });

  it("Codex aguardando sem leitura: só a mensagem", () => {
    const el = card(codex({ status: "backoff", ring: null, windows: [], retryAt: null }));
    expect(el.querySelectorAll(".usage-card__row")).toHaveLength(0);
    expect(el.textContent).toContain("O Codex pediu para esperar.");
  });
});

describe("anéis que abrem card", () => {
  it("só os provedores que aparecem no notch, na ordem", () => {
    expect(notchProviders([codexSnapshot, okSnapshot])).toEqual(["claude", "codex"]);
    expect(
      notchProviders([okSnapshot, codex({ status: "none", noneReason: "notInstalled", ring: null })]),
    ).toEqual(["claude"]);
    expect(notchProviders([starting("claude"), codexSnapshot])).toEqual(["codex"]);
  });
});

describe("textos do Codex (FR-011, FR-016)", () => {
  it("rodapé de cada estado", () => {
    expect(footerText(codex({ status: "needsAuth", fetchedAt: null }), NOW)).toBe(
      "Entre no Codex para ver seu consumo aqui.",
    );
    expect(footerText(codex({ status: "needsAuth" }), NOW)).toBe(
      "Lido há 1 min. Entre no Codex para atualizar.",
    );
    expect(footerText(codex({ status: "backoff", retryAt: null }), NOW)).toBe(
      "O Codex pediu para esperar.",
    );
    expect(footerText(codex({ status: "backoff", retryAt: NOW + 15 * 60_000 }), NOW)).toMatch(
      /^O Codex pediu para esperar\. Nova tentativa às \d\d:\d\d\.$/,
    );
    expect(footerText(codex({ status: "error", ring: null }), NOW)).toBe(
      "Não consegui ler o consumo do Codex. Nova tentativa em 4 min.",
    );
    expect(footerText(codex({ status: "none", noneReason: "nothingMeasured" }), NOW)).toBe(
      "O Codex não informou nenhum limite para esta conta.",
    );
    expect(footerText(codex({ status: "stale", fetchedAt: NOW - 20 * 60_000 }), NOW)).toBe(
      "Dado de 20 min atrás: não consegui atualizar",
    );
  });

  it("linha das Configurações de cada estado", () => {
    expect(settingsLine(starting("codex"), NOW)).toBe("Codex: lendo...");
    expect(settingsLine(codexSnapshot, NOW)).toBe("Codex: conectado, lido há 1 min");
    expect(settingsLine(codex({ status: "needsAuth", fetchedAt: null }), NOW)).toBe(
      "Codex: login necessário",
    );
    expect(settingsLine(codex({ status: "none", noneReason: "notInstalled" }), NOW)).toBe(
      "Codex: não instalado",
    );
    expect(settingsLine(codex({ status: "none", noneReason: "nothingMeasured" }), NOW)).toBe(
      "Codex: sem medição",
    );
    expect(settingsLine(codex({ status: "error" }), NOW)).toBe("Codex: sem dados");
  });

  it("quando o Codex aparece no notch", () => {
    expect(cliInNotch(null)).toBe(false);
    expect(cliInNotch(codex({ status: "error", ring: null }))).toBe(false);
    expect(cliInNotch(codex({ status: "none", noneReason: "notInstalled" }))).toBe(false);
    for (const status of ["ok", "stale", "backoff", "needsAuth"] as const) {
      expect(cliInNotch(codex({ status }))).toBe(true);
    }
  });
});

describe("retratos por provedor", () => {
  it("evento troca só o provedor dele e mantém a ordem", () => {
    const list = mergeSnapshot([okSnapshot], codexSnapshot);
    expect(list.map((s) => s.provider)).toEqual(["claude", "codex"]);
    const updated = mergeSnapshot(list, { ...okSnapshot, status: "stale" });
    expect(updated.map((s) => s.provider)).toEqual(["claude", "codex"]);
    expect(updated[0].status).toBe("stale");
    expect(updated[1]).toBe(codexSnapshot);
  });
});
