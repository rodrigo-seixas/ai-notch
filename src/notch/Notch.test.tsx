import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { DropContent, Notch, dropContent, notchProviders } from "./Notch";
import type { ProviderId, ProviderSnapshot } from "./provider";

// Guarda do princípio VII (FR-012): fora de themeToCss.ts, nenhum arquivo da
// interface pode ter cor ou medida em px escrita à mão.
const root = join(__dirname, "..", "..");
const guarded = [
  "src/notch/notch.css",
  "src/notch/Notch.tsx",
  "src/notch/Ring.tsx",
  "src/notch/DropShape.tsx",
  "src/notch/CardRows.tsx",
  "src/notch/UsageCard.tsx",
  "src/notch/ProviderGlyph.tsx",
  "index.html",
  ...readdirSync(join(root, "src"))
    .filter((name) => name.endsWith(".css"))
    .map((name) => `src/${name}`),
];

describe("guarda de aparência fixa", () => {
  it.each(guarded)("%s não tem cor nem px fora das variáveis do tema", (file) => {
    const text = readFileSync(join(root, file), "utf8")
      // Comentários podem citar exemplos.
      .replace(/\/\*[\s\S]*?\*\//g, "")
      .replace(/^\s*\/\/.*$/gm, "");
    expect(text).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(text).not.toMatch(/\b(rgb|rgba|hsl|hsla)\(/);
    expect(text).not.toMatch(/\d+(\.\d+)?px/);
  });
});

// Mesma tabela que o Rust usa para o tamanho da janela (spec 006, R4).
describe("IAs no notch", () => {
  const table = JSON.parse(
    readFileSync(join(root, "tests/fixtures/notch-rows-cases.json"), "utf8"),
  ) as { cases: { name: string; snapshots: Partial<ProviderSnapshot>[]; shown: number; rows: number }[] };
  it.each(table.cases)("$name", ({ snapshots, shown, rows }) => {
    const full = snapshots.map((s) => ({
      ring: null,
      windows: [],
      plan: null,
      fetchedAt: null,
      retryAt: null,
      nextAttemptAt: null,
      ...s,
    })) as ProviderSnapshot[];
    const ids = notchProviders(full);
    expect(ids).toHaveLength(shown);
    expect(Math.min(4, Math.max(1, ids.length))).toBe(rows);
  });
});

describe("Notch", () => {
  it("mostra o ícone e o nome AI Notch", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement("div");
    act(() => createRoot(container).render(<Notch />));
    expect(container.textContent).toBe("AI Notch");
    expect(container.querySelector("img.notch__icon")).not.toBeNull();
  });
});

// Gota (spec 006, FR-005): até 2 IAs, anéis; com 3 ou mais, a de maior uso e
// "+N". Hoje só há duas IAs, então a regra é conferida com retratos sintéticos.
describe("conteúdo da Gota", () => {
  const snap = (provider: string, percent: number | null) =>
    ({
      provider,
      status: "ok",
      ring: percent === null ? null : { label: "5 h", percent, expired: false },
      windows: [],
      plan: null,
      fetchedAt: null,
      retryAt: null,
      nextAttemptAt: null,
    }) as unknown as ProviderSnapshot;

  it("até 2 IAs: mostra todas", () => {
    const s = [snap("claude", 40), snap("codex", 80)];
    expect(dropContent(s, ["claude", "codex"])).toEqual({ shown: ["claude", "codex"], more: 0 });
    expect(dropContent(s, ["codex"])).toEqual({ shown: ["codex"], more: 0 });
    expect(dropContent([], [])).toEqual({ shown: [], more: 0 });
  });

  it("3 ou mais: a de maior uso entre as que têm anel, e +N", () => {
    const s = [snap("claude", 40), snap("codex", null), snap("copilot", 85), snap("grok", 60)];
    const ids = ["claude", "codex", "copilot", "grok"] as ProviderId[];
    expect(dropContent(s, ids)).toEqual({ shown: ["copilot"], more: 3 });
    const noRing = [snap("claude", null), snap("codex", null), snap("copilot", null)];
    expect(dropContent(noRing, ["claude", "codex", "copilot"] as ProviderId[])).toEqual({
      shown: ["claude"],
      more: 2,
    });
  });

  it("desenha o fundo, os anéis e, sem IA, o nome do app", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    const drop = { width: 116, height: 40, shoulder: 10, edge: "top" as const };
    await act(async () =>
      r.render(<Notch shape="drop" drop={drop} snapshots={[snap("claude", 40), snap("codex", 80)]} />),
    );
    expect(el.querySelector(".notch--drop svg.notch__drop")).not.toBeNull();
    expect(el.querySelectorAll(".notch--drop .notch__provider")).toHaveLength(2);
    expect(el.querySelector(".notch__more")).toBeNull();
    await act(async () => r.render(<Notch shape="drop" drop={drop} snapshots={[]} />));
    expect(el.textContent).toContain("AI Notch");
    r.unmount();
  });
});

describe("Gota com 3 ou mais IAs", () => {
  const snap = (provider: string, percent: number) =>
    ({
      provider,
      status: "ok",
      ring: { label: "5 h", percent, expired: false },
      windows: [],
      plan: null,
      fetchedAt: null,
      retryAt: null,
      nextAttemptAt: null,
    }) as unknown as ProviderSnapshot;

  it.each([3, 4])("%i IAs: desenha a de maior uso e o +N com nome para o leitor de tela", async (n) => {
    const all = ["claude", "codex", "copilot", "grok"].slice(0, n);
    const snapshots = all.map((id, i) => snap(id, i === 1 ? 90 : 20 + i));
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () =>
      r.render(
        <DropContent snapshots={snapshots} ids={all as ProviderId[]} warningAt={70} criticalAt={90} />,
      ),
    );
    const shown = el.querySelectorAll(".notch__provider");
    expect(shown).toHaveLength(1);
    expect(shown[0].getAttribute("data-provider")).toBe("codex");
    const more = el.querySelector(".notch__more")!;
    expect(more.textContent).toBe(`+${n - 1}`);
    expect(more.getAttribute("role")).toBe("img");
    expect(more.getAttribute("aria-label")).toBe(`e mais ${n - 1} IAs no card`);
    r.unmount();
  });

  it("o +N usa a cor do texto do tema, que já tem o contraste conferido", () => {
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8");
    expect(css).toMatch(/\.notch__more \{[^}]*color: var\(--notch-fg\);/);
  });

  it("o desenho da Gota fica atrás do conteúdo (as partes das IAs não geram caixa)", () => {
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    expect(css).toMatch(/\.notch__provider \{[^}]*display: contents;/);
    expect(css).toMatch(/\.notch--drop \{\s*isolation: isolate;/);
    expect(css).toMatch(/\.notch__drop \{\s*z-index: -1;/);
  });

  it("a sombra da Gota é cortada do lado da tela, no topo e na base", () => {
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8");
    expect(css).toMatch(/\.notch__drop \{[^}]*clip-path: inset\(0 -100vw -100vw -100vw\);/);
    expect(css).toMatch(/\.notch-frame--bottom \.notch__drop \{\s*clip-path: inset\(-100vw -100vw 0 -100vw\);/);
  });
});
