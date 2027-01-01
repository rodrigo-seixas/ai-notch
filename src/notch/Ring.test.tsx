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

/** Fração desenhada pelo arco: ângulo do ponto final, do topo no sentido horário. */
function drawn(el: Element): number {
  const value = el.querySelector(".ring__value");
  if (!value) return 0;
  const d = value.getAttribute("d")!;
  if ((d.match(/A/g) ?? []).length === 2) return 1;
  const large = Number(d.split("A")[1].trim().split(/\s+/)[3]);
  const [x, y] = d.trim().split(/\s+/).slice(-2).map(Number);
  let t = (Math.atan2(y - 18, x - 18) + Math.PI / 2) / (2 * Math.PI);
  if (t < 0) t += 1;
  if (large === 1 && t < 0.5) t += 1;
  return t;
}

const ring = (percent: number, dimmed = false) =>
  render(<Ring percent={percent} warningAt={70} criticalAt={90} dimmed={dimmed} label="Sessão atual (5 h)" />);

describe("anel", () => {
  it("desenha o percentual e o escreve ao lado", () => {
    const el = ring(37);
    expect(el.textContent).toBe("37%");
    expect(drawn(el)).toBeCloseTo(0.37, 3);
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
    expect(drawn(el)).toBe(1);
    expect(el.textContent).toBe("104%");
  });

  it("o arco segue o percentual em qualquer tamanho: caminho, sem tracejado (bug do anel do Claude)", () => {
    for (const p of [1, 4, 25, 26, 50, 51, 70, 99]) {
      const el = ring(p);
      expect(drawn(el)).toBeCloseTo(p / 100, 3);
      expect(el.querySelector(".ring__value")!.getAttribute("stroke-dasharray")).toBeNull();
    }
    expect(ring(0).querySelector(".ring__value")).toBeNull();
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
    // Spec 017: sem leitura, só o ícone e o "!"; o estado fica no rótulo.
    const login = notch({ status: "needsAuth", ring: null }).querySelector(".notch__status")!;
    expect(login.textContent).toBe("!");
    expect(login.getAttribute("aria-label")).toBe("Login do Claude expirado");
    expect(login.querySelector('[data-logo="claude"]')).not.toBeNull();
    expect(notch({ status: "error", ring: null }).querySelector(".notch__status")!.getAttribute("aria-label")).toBe(
      "Claude: Sem dados",
    );
  });

  it("backoff sem leitura diz que está aguardando, sem 0%", () => {
    // Aguardando não é erro: sinal neutro, sem o "!" vermelho (princípio III).
    const el = notch({ status: "backoff", ring: null, windows: [] });
    expect(el.textContent).toBe("—");
    expect(el.querySelector(".notch__alert")).toBeNull();
    expect(el.querySelector(".notch__status")!.getAttribute("aria-label")).toBe("Claude: Aguardando");
    expect(el.querySelector(".ring")).toBeNull();
  });

  it.each([
    [{ status: "none", noneReason: "nothingMeasured" }, "Claude: Sem medição"],
    [{ status: "stale" }, "Claude: Dado antigo"],
  ] as const)("sem leitura e sem falha: sinal neutro %#", (patch, label) => {
    const el = notch({ ...patch, ring: null, windows: [] } as Partial<ProviderSnapshot>);
    const status = el.querySelector(".notch__status")!;
    expect(status.textContent).toBe("—");
    expect(status.getAttribute("aria-label")).toBe(label);
    expect(el.querySelector(".notch__alert")).toBeNull();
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
    expect(el.querySelector(".ring__value")).toBeNull();
    // Sem faixa de cor para um dado que já não vale.
    expect(el.querySelector(".ring--expired")).not.toBeNull();
    expect(el.querySelector(".ring")!.getAttribute("aria-label")).toBe(
      "Sessão atual (5 h): sem dado atual, a janela reiniciou",
    );
  });
});
