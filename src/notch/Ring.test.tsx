import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Notch } from "./Notch";
import { Ring } from "./Ring";
import type { ProviderSnapshot } from "./provider";
import { okSnapshot } from "./fixtures";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

const ring = (percent: number, dimmed = false) =>
  render(<Ring percent={percent} warningAt={70} criticalAt={90} dimmed={dimmed} label="Sessão atual (5 h)" />);

describe("anel", () => {
  it("desenha o percentual e o escreve ao lado", () => {
    const el = ring(37);
    expect(el.textContent).toBe("37%");
    const value = el.querySelector(".ring__value")!;
    const [filled] = value.getAttribute("stroke-dasharray")!.split(" ").map(Number);
    expect(filled).toBeCloseTo(37, 0);
    expect(el.querySelector("[role=img]")!.getAttribute("aria-label")).toBe(
      "Sessão atual (5 h): 37% usado",
    );
  });

  it("muda de faixa em 70 e 90", () => {
    expect(ring(69).querySelector(".ring--normal")).not.toBeNull();
    expect(ring(75).querySelector(".ring--warning")).not.toBeNull();
    expect(ring(92).querySelector(".ring--critical")).not.toBeNull();
  });

  it("acima de 100 desenha cheio e escreve o valor informado", () => {
    const el = ring(104);
    const [filled] = el.querySelector(".ring__value")!.getAttribute("stroke-dasharray")!.split(" ").map(Number);
    expect(filled).toBeCloseTo(100, 0);
    expect(el.textContent).toBe("104%");
  });

  it("esmaecido avisa no rótulo acessível", () => {
    const el = ring(37, true);
    expect(el.querySelector(".ring--dimmed")).not.toBeNull();
    expect(el.querySelector("[role=img]")!.getAttribute("aria-label")).toContain("dado antigo");
  });
});

describe("notch com estados", () => {
  const notch = (patch: Partial<ProviderSnapshot>) =>
    render(<Notch snapshots={[{ ...okSnapshot, ...patch }]} />);

  it("ok mostra o anel; sem retrato mostra o nome do app", () => {
    expect(notch({}).querySelector(".ring")).not.toBeNull();
    expect(render(<Notch />).textContent).toBe("AI Notch");
  });

  it("dado ausente nunca vira 0%", () => {
    for (const patch of [
      { status: "error" as const, ring: null },
      { status: "needsAuth" as const, ring: null },
      { status: "none" as const, noneReason: "notConnected" as const, ring: null },
      { status: "none" as const, noneReason: "nothingMeasured" as const, ring: null },
    ]) {
      const el = notch(patch);
      expect(el.querySelector(".ring")).toBeNull();
      expect(el.textContent).not.toContain("0%");
    }
    expect(notch({ status: "needsAuth", ring: null }).textContent).toContain("Login");
    expect(notch({ status: "error", ring: null }).textContent).toContain("Sem dados");
  });

  it("backoff sem leitura diz que está aguardando, sem 0%", () => {
    const el = notch({ status: "backoff", ring: null, windows: [] });
    expect(el.textContent).toContain("Aguardando");
    expect(el.querySelector(".ring")).toBeNull();
  });

  it("stale e backoff com leitura mostram o anel esmaecido", () => {
    expect(notch({ status: "stale" }).querySelector(".ring--dimmed")).not.toBeNull();
    expect(notch({ status: "backoff" }).querySelector(".ring--dimmed")).not.toBeNull();
  });
});

describe("login vencido (v0.3.1)", () => {
  const notch = (patch: Partial<ProviderSnapshot>) =>
    render(<Notch snapshots={[{ ...okSnapshot, ...patch }]} />);

  it("mantém o último percentual esmaecido, com o alerta de login", () => {
    const el = notch({ status: "needsAuth" });
    expect(el.textContent).toContain("37%");
    expect(el.querySelector(".ring--dimmed")).not.toBeNull();
    expect(el.querySelector(".notch__alert")!.getAttribute("aria-label")).toBe(
      "Login do Claude expirado",
    );
    expect(el.textContent).not.toContain("Login");
  });

  it("depois do reinício da janela, mostra — e o anel vazio", () => {
    const el = notch({
      status: "needsAuth",
      ring: { label: "Sessão atual (5 h)", percent: 37, expired: true },
    });
    expect(el.textContent).toContain("—");
    expect(el.textContent).not.toContain("37%");
    const value = el.querySelector(".ring__value")!;
    const [filled] = value.getAttribute("stroke-dasharray")!.split(" ").map(Number);
    expect(filled).toBe(0);
    // Sem faixa de cor para um dado que já não vale.
    expect(el.querySelector(".ring--expired")).not.toBeNull();
    expect(el.querySelector(".ring")!.getAttribute("aria-label")).toBe(
      "Claude, Sessão atual (5 h): sem dado atual, a janela reiniciou",
    );
  });
});
