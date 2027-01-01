// Spec 013: anel da semana, mais fino, em volta do anel da sessão.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Notch } from "./Notch";
import { LOGO, OUTER_PAD, R_OUTER, Ring } from "./Ring";
import { codexSnapshot, grokSnapshot, okSnapshot } from "./fixtures";
import type { ProviderSnapshot } from "./provider";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function render(node: React.ReactNode) {
  const container = document.createElement("div");
  act(() => createRoot(container).render(node));
  return container;
}

/** Fração do arco pelo ângulo do ponto final (mesma conta do Ring.test). */
function fraction(d: string): number {
  if ((d.match(/A/g) ?? []).length === 2) return 1;
  const large = Number(d.split("A")[1].trim().split(/\s+/)[3]);
  const [x, y] = d.trim().split(/\s+/).slice(-2).map(Number);
  let t = (Math.atan2(y - 18, x - 18) + Math.PI / 2) / (2 * Math.PI);
  if (t < 0) t += 1;
  if (large === 1 && t < 0.5) t += 1;
  return t;
}

const week = (percent: number, expired = false) => ({ label: "Semana", percent, expired });
const claude: ProviderSnapshot = { ...okSnapshot, outerRing: week(10) };

describe("anel duplo", () => {
  it("sessão por dentro e semana por fora, cada uma com o próprio percentual", () => {
    const el = render(
      <Ring percent={1} warningAt={70} criticalAt={90} dimmed={false} label="Sessão atual (5 h)" outer={week(10)} />,
    );
    // O anel da sessão não muda: a semana fica por fora, e o desenho ganha margem.
    const single = render(<Ring percent={1} warningAt={70} criticalAt={90} dimmed={false} label="Sessão" />);
    expect(el.querySelector(".ring__track")!.getAttribute("r")).toBe(single.querySelector(".ring__track")!.getAttribute("r"));
    expect(el.querySelector(".ring__svg")!.getAttribute("viewBox")).toBe(`${-OUTER_PAD} ${-OUTER_PAD} ${36 + 2 * OUTER_PAD} ${36 + 2 * OUTER_PAD}`);
    expect(R_OUTER + 1).toBeLessThanOrEqual(18 + OUTER_PAD);
    // Trilho e arco de fora começam no topo (pontilhado alinhado).
    const track = el.querySelector(".ring__outer-track")!.getAttribute("d")!;
    expect(track.startsWith(`M 18.000 ${(18 - R_OUTER).toFixed(3)}`)).toBe(true);
    expect(R_OUTER).toBeGreaterThan(Number(el.querySelector(".ring__track")!.getAttribute("r")) + 3);
    expect(fraction(el.querySelector(".ring__value")!.getAttribute("d")!)).toBeCloseTo(0.01, 3);
    expect(fraction(el.querySelector(".ring__outer-value")!.getAttribute("d")!)).toBeCloseTo(0.1, 3);
    // O texto ao lado continua sendo a sessão; os dois vão para o leitor de tela.
    expect(el.textContent).toBe("1%");
    expect(el.querySelector("[role=img]")!.getAttribute("aria-label")).toBe(
      "Sessão atual (5 h): 1% usado; Semana: 10% usado",
    );
  });

  it("a semana tem a própria faixa de cor e some o arco quando reiniciou", () => {
    const hot = render(
      <Ring percent={10} warningAt={70} criticalAt={90} dimmed={false} label="Sessão" outer={week(95)} />,
    );
    expect(hot.querySelector(".ring__outer")!.classList.contains("ring__outer--critical")).toBe(true);
    expect(hot.querySelector(".ring")!.classList.contains("ring--normal")).toBe(true);
    const reset = render(
      <Ring percent={10} warningAt={70} criticalAt={90} dimmed={false} label="Sessão" outer={week(40, true)} />,
    );
    expect(reset.querySelector(".ring__outer-value")).toBeNull();
    expect(reset.querySelector(".ring__outer-track")).not.toBeNull();
    expect(reset.querySelector("[role=img]")!.getAttribute("aria-label")).toContain(
      "Semana: sem dado atual, a janela reiniciou",
    );
  });

  it("0% na semana: só o trilho, nunca um arco", () => {
    const el = render(<Ring percent={5} warningAt={70} criticalAt={90} dimmed={false} label="Sessão" outer={week(0)} />);
    expect(el.querySelector(".ring__outer-value")).toBeNull();
  });

  it("sem semana, o anel fica como antes (Grok e Codex Free)", () => {
    const el = render(<Notch snapshots={[grokSnapshot, codexSnapshot]} />);
    expect(el.querySelector('[data-ring="week"]')).toBeNull();
    for (const svg of el.querySelectorAll(".ring__svg")) expect(svg.getAttribute("viewBox")).toBe("0 0 36 36");
  });

  it("no notch, o Claude ganha o anel da semana", () => {
    const el = render(<Notch snapshots={[claude, grokSnapshot]} />);
    const rings = [...el.querySelectorAll(".ring")];
    expect(rings[0].querySelector('[data-ring="week"]')).not.toBeNull();
    expect(rings[0].getAttribute("aria-label")).toBe("Claude, Sessão atual (5 h): 37% usado; Semana: 10% usado");
    expect(rings[1].querySelector('[data-ring="week"]')).toBeNull();
  });

  it("o pontilhado é só estilo, ligado pela classe do quadro, e usa a espessura do tema", () => {
    const css = readFileSync(join(__dirname, "notch.css"), "utf8");
    expect(css).toMatch(/\.notch-frame--week-dotted \.ring__outer-value[\s\S]*?stroke-dasharray: 0 calc\(min\(var\(--ring-width\)/);
    expect(css).toMatch(/\.ring__outer-value \{[\s\S]*?stroke-width: calc\(var\(--ring-width\) \* 0\.5\)/);
    // O desenho com a semana cresce para fora, fora do Furo.
    expect(css).toMatch(/\.ring--outer:not\(\.ring--inside\) \.ring__svg \{[\s\S]*?calc\(var\(--ring-size\) \* 46 \/ 36\)/);
    // Teto de espessura com os dois anéis (ringWidth alto no tema).
    expect(css).toMatch(/\.ring--outer \.ring__value \{[\s\S]*?min\(var\(--ring-width\), calc\(var\(--ring-size\) \* 0\.14\)\)/);
  });

  it("o ícone tem o mesmo tamanho com e sem o anel da semana (0.13.1)", () => {
    const logo = (outer: ReturnType<typeof week> | null) =>
      render(
        <Ring percent={5} warningAt={70} criticalAt={90} dimmed={false} label="S" provider="claude" outer={outer} />,
      ).querySelector(".provider-logo")!;
    for (const attr of ["width", "x"]) expect(logo(week(10)).getAttribute(attr)).toBe(logo(null).getAttribute(attr));
    expect(logo(null).getAttribute("width")).toBe(String(LOGO));
  });

  it("no Furo, o texto dentro não muda e o aviso de dado antigo vale para a semana", () => {
    const el = render(
      <Ring percent={100} warningAt={70} criticalAt={90} dimmed label="Sessão" inside outer={week(99)} />,
    );
    const plain = render(<Ring percent={100} warningAt={70} criticalAt={90} dimmed label="Sessão" inside />);
    // O texto é HTML, na fonte do tema; só o anel cresce (spec 015, FR-001).
    expect(el.querySelector(".ring__inside")!.tagName).toBe("SPAN");
    expect(el.querySelector(".ring__inside")!.className).toBe(plain.querySelector(".ring__inside")!.className);
    // Nenhuma regra muda a fonte do texto: vale a do tema em toda forma.
    const css = readFileSync(join(__dirname, "notch.css"), "utf8");
    for (const sel of [/\.ring__inside[^{]*\{([^}]*)\}/g, /\.ring__text[^{]*\{([^}]*)\}/g])
      for (const m of css.matchAll(sel)) expect(m[1]).not.toMatch(/font-size/);
    // Só o anel cresce, medido pela fonte do tema.
    expect(css).toMatch(/\.ring--inside \.ring__svg \{[\s\S]*?width: calc\(var\(--notch-font-size\) \* 3\.2\)/);
    expect(css).toMatch(/\.ring--inside\.ring--outer \.ring__svg \{[\s\S]*?calc\(var\(--notch-font-size\) \* 3\.2 \* 46 \/ 36\)/);
    expect(el.querySelector(".ring__inside")!.textContent).toBe("100%");
    expect(el.querySelector("[role=img]")!.getAttribute("aria-label")).toBe(
      "Sessão: 100% usado (dado antigo); Semana: 99% usado (dado antigo)",
    );
    expect(el.querySelector(".ring")!.classList.contains("ring--outer")).toBe(true);
  });
});
