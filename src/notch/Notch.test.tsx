import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { DropContent, Notch, PartsContent, notchProviders } from "./Notch";
import { MAX_SHOWN, partsGeometry } from "./parts";
import { codexSnapshot, defaultState, grokSnapshot, okSnapshot } from "./fixtures";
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
  "src/notch/ProviderLogo.tsx",
  "src/notch/parts.ts",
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
  ) as {
    cases: {
      name: string;
      snapshots: Partial<ProviderSnapshot>[];
      shown: number;
      rows: number;
      chosen?: ProviderId[];
      ids?: ProviderId[];
    }[];
  };
  it.each(table.cases)("$name", ({ snapshots, shown, rows, chosen, ids: expected }) => {
    const full = snapshots.map((s) => ({
      ring: null,
      windows: [],
      plan: null,
      fetchedAt: null,
      retryAt: null,
      nextAttemptAt: null,
      ...s,
    })) as ProviderSnapshot[];
    const ids = notchProviders(full, chosen);
    expect(ids).toHaveLength(shown);
    if (expected) expect(ids).toEqual(expected);
    expect(Math.min(MAX_SHOWN, Math.max(1, ids.length))).toBe(rows);
  });
});

describe("Notch", () => {
  it("sem IA, mostra só o nome AI Notch, sem o ícone (spec 015, FR-003)", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement("div");
    act(() => createRoot(container).render(<Notch />));
    expect(container.textContent).toBe("AI Notch");
    expect(container.querySelector("img.notch__icon")).toBeNull();
  });
});

// Gota (spec 006, FR-005; spec 010, FR-007): até 3 IAs, anéis; com 4 ou mais,
// as 2 de maior uso e "+N". Hoje só há duas IAs, então a regra é conferida
// com retratos sintéticos.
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

describe("Gota com 3 e 4 IAs", () => {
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

  it("3 IAs: os 3 anéis, sem +N (spec 010, FR-007)", async () => {
    const all = ["claude", "codex", "copilot"] as ProviderId[];
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () =>
      r.render(<DropContent snapshots={all.map((id) => snap(id, 30))} ids={all} warningAt={70} criticalAt={90} />),
    );
    expect([...el.querySelectorAll(".notch__provider")].map((x) => x.getAttribute("data-provider"))).toEqual(all);
    expect(el.querySelector(".notch__more")).toBeNull();
    r.unmount();
  });

  it("4 IAs: os 4 anéis, na ordem do notch, sem +N (v0.17.0)", async () => {
    const all = ["claude", "codex", "copilot", "grok"] as ProviderId[];
    const snapshots = all.map((id, i) => snap(id, i === 1 ? 90 : i === 3 ? 80 : 20));
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () =>
      r.render(<DropContent snapshots={snapshots} ids={all} warningAt={70} criticalAt={90} />),
    );
    const shown = el.querySelectorAll(".notch__provider");
    expect([...shown].map((x) => x.getAttribute("data-provider"))).toEqual(all);
    expect(el.querySelectorAll(".ring")).toHaveLength(4);
    expect(el.querySelector(".notch__more")).toBeNull();
    r.unmount();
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

// Formas com partes (spec 010).
describe("Furo na tela, Dividido e Líquido", () => {
  const snap = (provider: string, percent: number) =>
    ({
      provider,
      status: "ok",
      noneReason: null,
      ring: { label: "5 h", percent, expired: false },
      windows: [],
      plan: null,
      fetchedAt: null,
      retryAt: null,
      nextAttemptAt: null,
    }) as unknown as ProviderSnapshot;
  const three = [snap("claude", 37), snap("codex", 82), snap("copilot", 95)];
  // O Copilot ainda não está na ordem padrão (spec 016): estes casos o pedem.
  const withCopilot = ["claude", "codex", "copilot", "grok"] as ProviderId[];

  it("a conta das partes é a mesma do Rust (tabela comum)", () => {
    const table = JSON.parse(readFileSync(join(root, "tests/fixtures/shape-parts-cases.json"), "utf8")) as {
      cases: { name: string; shape: "punch" | "split" | "liquid"; rows: number; scale: number; expected: unknown }[];
    };
    const theme = { ...defaultState.theme, size: { width: 240, height: 43.2 } };
    for (const c of table.cases) {
      expect(partsGeometry(theme, c.scale, c.shape, c.rows), c.name).toEqual(c.expected);
    }
  });

  it.each(["punch", "split", "liquid"] as const)("%s: uma parte por IA, lado a lado, até 3", async (shape) => {
    const el = document.createElement("div");
    const r = createRoot(el);
    const g = partsGeometry({ ...defaultState.theme, size: { width: 240, height: 43.2 } }, 1, shape, 3);
    await act(async () =>
      r.render(<Notch shape={shape} snapshots={three} order={withCopilot} parts={{ width: g.width, gap: g.gap, scale: 1 }} />),
    );
    const parts = [...el.querySelectorAll<HTMLElement>(`.notch--${shape} .notch__part`)];
    expect(parts.map((p) => p.getAttribute("data-provider"))).toEqual(["claude", "codex", "copilot"]);
    expect(parts.map((p) => p.style.left)).toEqual(g.xs.map((x) => `${x}px`));
    // Cada anel com o nome no rótulo e o percentual escrito (princípio V).
    expect(parts[1].querySelector(".ring")!.getAttribute("aria-label")).toBe("Codex, 5 h: 82% usado");
    expect(parts[1].textContent).toContain("82%");
    // A do meio não anda para chegar ao centro; as das pontas, sim.
    expect(parts[1].style.getPropertyValue("--to-center")).toBe("0px");
    expect(parseFloat(parts[0].style.getPropertyValue("--to-center"))).toBeGreaterThan(0);
    expect(el.querySelector(".notch__blobs") !== null).toBe(shape === "liquid");
    expect(el.querySelector("filter#notch-goo") !== null).toBe(shape === "liquid");
    r.unmount();
  });

  it("Furo: percentual dentro do anel e o ícone da IA num selo", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () =>
      r.render(<Notch shape="punch" snapshots={three.slice(0, 1)} parts={{ width: 44, gap: 12, scale: 1 }} />),
    );
    // Texto HTML na fonte do tema, como nas outras formas (spec 015, FR-001).
    expect(el.querySelector(".ring--inside .ring__inside")!.textContent).toBe("37%");
    expect(el.querySelector(".ring--inside text")).toBeNull();
    expect(el.querySelector('.notch__badge[data-logo="claude"]')).not.toBeNull();
    r.unmount();
  });

  it("sem IA, uma parte com o app; com 4, uma parte para cada IA", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () => r.render(<Notch shape="split" snapshots={[]} parts={{ width: 104, gap: 12, scale: 1 }} />));
    expect(el.querySelectorAll(".notch__part")).toHaveLength(1);
    expect(el.textContent).toContain("AI Notch");
    await act(async () =>
      r.render(<Notch shape="punch" snapshots={[]} parts={{ width: 44, gap: 12, scale: 1 }} />),
    );
    expect(el.querySelector('img[alt="AI Notch"]')).not.toBeNull();
    const four = [...three, snap("grok", 10)];
    await act(async () =>
      r.render(
        <PartsContent
          shape="split"
          parts={{ width: 452, gap: 12, scale: 1 }}
          snapshots={four}
          ids={["claude", "codex", "copilot", "grok"]}
          warningAt={70}
          criticalAt={90}
        />,
      ),
    );
    const parts = el.querySelectorAll(".notch__part");
    expect(parts).toHaveLength(4);
    expect(el.querySelector(".notch__more")).toBeNull();
    r.unmount();
  });

  it("Pílula com 4 IAs mostra os 4 anéis, sem +N (v0.17.0)", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    const four = [...three, snap("grok", 10)];
    await act(async () =>
      r.render(<Notch shape="pill" snapshots={four} order={["claude", "codex", "copilot", "grok"]} />),
    );
    expect(el.querySelectorAll(".notch__provider")).toHaveLength(4);
    expect(el.querySelector(".notch__more")).toBeNull();
    r.unmount();
  });

  it("Pílula com 3 IAs mostra os 3 anéis", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () => r.render(<Notch shape="pill" snapshots={three} order={withCopilot} />));
    expect(el.querySelectorAll(".ring")).toHaveLength(3);
    expect(el.querySelector(".notch__more")).toBeNull();
    r.unmount();
  });

  it("CSS do Líquido: só a transição anima, a camada dos fundos tem o filtro e reduzir movimento para tudo", () => {
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    const [main, reduced] = css.split("@media (prefers-reduced-motion: reduce)");
    expect(main).toMatch(/\.notch__blobs \{[^}]*filter: url\(#notch-goo\) var\(--notch-parts-shadow\);/);
    expect(main).toMatch(
      /\.notch-frame--concealed \.notch--liquid \.notch__blob,\s*\.notch-frame--concealed \.notch--liquid \.notch__part \{\s*transform: translateX\(var\(--to-center\)\) scale\(0\.7\);/,
    );
    expect(main).not.toMatch(/animation:/);
    expect(reduced).toMatch(/\.notch--liquid \.notch__blob,\s*\.notch--liquid \.notch__part \{\s*transition: none;/);
  });
});

describe("formas com partes: estados sem anel e atribuição (revisão de QA da spec 010)", () => {
  const base = {
    windows: [],
    plan: null,
    fetchedAt: null,
    retryAt: null,
    nextAttemptAt: null,
    ring: null,
  };
  it.each(["punch", "split", "liquid"] as const)("%s: sem anel, ícone e sinal, estado no rótulo (spec 017)", async (shape) => {
    const snaps = [
      { ...base, provider: "claude", status: "error", noneReason: null },
      { ...base, provider: "codex", status: "needsAuth", noneReason: null },
    ] as unknown as ProviderSnapshot[];
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () => r.render(<Notch shape={shape} snapshots={snaps} parts={{ width: 220, gap: 12, scale: 1 }} />));
    const status = [...el.querySelectorAll(".notch__part-status")];
    expect(status).toHaveLength(2);
    expect(status[0].getAttribute("role")).toBe("img");
    expect(status[0].getAttribute("aria-label")).toBe("Claude: Sem dados");
    expect(status[0].textContent).toBe("!");
    expect(status[1].getAttribute("aria-label")).toBe("Login do Codex necessário");
    expect(status[1].textContent).toBe("!");
    expect(status[1].querySelector('[data-logo="codex"]')).not.toBeNull();
    r.unmount();
  });

  it("o aviso de terceiros e o texto do instalador citam o Lobe Icons e cada marca usada (FR-009)", async () => {
    const { PROVIDER_LOGOS } = await import("./providerLogos");
    const { PROVIDER_NAMES } = await import("./provider");
    const notices = readFileSync(join(root, "THIRD-PARTY-NOTICES.md"), "utf8");
    const installer = readFileSync(join(root, "src-tauri/windows/instalador-aviso.txt"), "utf8");
    for (const text of [notices, installer]) {
      expect(text).toContain("Copyright (c) 2023 LobeHub");
      for (const id of Object.keys(PROVIDER_LOGOS) as ProviderId[]) expect(text).toContain(PROVIDER_NAMES[id]);
    }
    // O aviso "/*!" fica no app compilado (vite.config.ts mantém os comentários legais).
    expect(readFileSync(join(root, "src/notch/providerLogos.ts"), "utf8")).toMatch(/\/\*! Ícones das IAs: Lobe Icons/);
    expect(readFileSync(join(root, "vite.config.ts"), "utf8")).toMatch(/comments: \{ legal: true \}/);
  });

  it("Líquido: a bolha nova sai do centro (@starting-style) e as outras abrem espaço", () => {
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    expect(css).toMatch(
      /@starting-style \{\s*\.notch--liquid \.notch__blob,\s*\.notch--liquid \.notch__part \{\s*transform: translateX\(var\(--to-center\)\) scale\(0\.7\);/,
    );
    expect(css).toMatch(/left var\(--notch-reveal-duration\)/);
    expect(css).toMatch(/\.notch__blobs \{[^}]*filter: url\(#notch-goo\) var\(--notch-parts-shadow\);/);
  });
});

// Spec 011, história 4: IA sem login vira "!" vermelho e some (FR-008 a FR-011).
describe("IA sem login (spec 011)", () => {
  const base = {
    windows: [],
    plan: null,
    fetchedAt: null,
    retryAt: null,
    nextAttemptAt: null,
    ring: null,
  };
  const off = (provider: string, hidden = false) =>
    ({ ...base, provider, status: "none", noneReason: "notConnected", hidden }) as unknown as ProviderSnapshot;
  const ok = {
    ...base,
    provider: "claude",
    status: "ok",
    noneReason: null,
    fetchedAt: 1,
    ring: { label: "5 h", percent: 40, expired: false },
  } as unknown as ProviderSnapshot;
  const render = async (node: ReactNode) => {
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () => r.render(node));
    return { el, r };
  };

  it.each(["pill", "card", "drop", "punch", "split", "liquid"] as const)(
    "%s: só o \"!\" vermelho, sem o texto, com o nome para o leitor de tela",
    async (shape) => {
      const { el, r } = await render(
        <Notch
          shape={shape}
          snapshots={[off("claude")]}
          parts={{ width: 60, gap: 12, scale: 1 }}
          drop={{ width: 96, height: 40, shoulder: 10, edge: "top" }}
        />,
      );
      const alert = el.querySelector(".notch__alert--disconnected")!;
      expect(alert.textContent).toBe("!");
      expect(alert.getAttribute("role")).toBe("img");
      expect(alert.getAttribute("aria-label")).toBe("Claude: não conectado");
      expect(el.textContent).not.toMatch(/não conectado/);
      r.unmount();
    },
  );

  it("o Codex sem login também aparece como \"!\" até sumir", () => {
    expect(notchProviders([ok, off("codex")])).toEqual(["claude", "codex"]);
    expect(notchProviders([ok, off("codex", true)])).toEqual(["claude"]);
  });

  it.each(["pill", "card", "drop", "punch", "split", "liquid"] as const)("%s: escondidas pelo Rust saem do notch; nenhuma, \"AI Notch\"", async (shape) => {
    expect(notchProviders([off("claude", true), off("codex", true)])).toEqual([]);
    const { el, r } = await render(
      <Notch
        shape={shape}
        snapshots={[off("claude", true), off("codex", true)]}
        parts={{ width: 60, gap: 12, scale: 1 }}
        drop={{ width: 96, height: 40, shoulder: 10, edge: "top" }}
      />,
    );
    const name = el.textContent!.includes("AI Notch") || el.querySelector('img[alt="AI Notch"]') !== null;
    expect(name).toBe(true);
    expect(el.querySelector(".notch__alert")).toBeNull();
    r.unmount();
  });

  it("login vencido mantém o aviso de login, não o de sem login", async () => {
    const expired = { ...ok, status: "needsAuth" } as ProviderSnapshot;
    const { el, r } = await render(<Notch shape="pill" snapshots={[expired]} />);
    expect(el.querySelector(".notch__alert--disconnected")).toBeNull();
    expect(el.querySelector(".notch__alert")).not.toBeNull();
    r.unmount();
  });

  it("Furo na tela: o \"!\" do login vencido vira selo no canto e não achata (bug de 02/01/2027)", async () => {
    const expired = { ...ok, status: "needsAuth" } as ProviderSnapshot;
    const parts = { width: 158, gap: 6, scale: 1, vertical: false };
    const { el, r } = await render(<Notch shape="punch" snapshots={[expired, codexSnapshot]} parts={parts} />);
    const claude = el.querySelector('[data-provider="claude"]')!;
    const alert = claude.querySelector(".notch__alert")!;
    expect(alert.classList.contains("notch__alert--badge")).toBe(true);
    expect(claude.querySelector(".ring")).not.toBeNull();
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8");
    expect(css).toMatch(/\.notch__alert \{[^}]*flex: none/);
    expect(css).toMatch(/\.notch__alert--badge \{[^}]*position: absolute/);
    r.unmount();
    // Em pé, nas laterais, o selo continua no canto.
    const standing = await render(
      <Notch shape="punch" snapshots={[expired, codexSnapshot]} parts={{ ...parts, vertical: true }} />,
    );
    expect(standing.el.querySelector('[data-provider="claude"] .notch__alert--badge')).not.toBeNull();
    standing.r.unmount();
    // Nas outras formas, o "!" continua ao lado do anel.
    const pill = await render(<Notch shape="pill" snapshots={[expired]} />);
    expect(pill.el.querySelector(".notch__alert--badge")).toBeNull();
    pill.r.unmount();
    const split = await render(<Notch shape="split" snapshots={[expired, codexSnapshot]} parts={parts} />);
    expect(split.el.querySelector(".notch__alert")).not.toBeNull();
    expect(split.el.querySelector(".notch__alert--badge")).toBeNull();
    split.r.unmount();
  });
});

describe("formas em pé na lateral (spec 016)", () => {
  const mount = (node: ReactNode) => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement("div");
    act(() => createRoot(container).render(node));
    return container;
  };
  const snaps = [okSnapshot, codexSnapshot, grokSnapshot];

  it("as partes empilham de cima para baixo e o Líquido some na vertical", () => {
    const el = mount(
      <Notch shape="liquid" snapshots={snaps} parts={{ width: 300, gap: 6, scale: 1, vertical: true }} />,
    );
    const parts = [...el.querySelectorAll<HTMLElement>(".notch__part")];
    expect(parts).toHaveLength(3);
    expect(parts.map((p) => p.style.top)).toEqual(["0px", "102px", "204px"]);
    expect(parts[0].style.height).toBe("96px");
    expect(parts[0].style.width).toBe("100%");
    expect(parts[0].style.getPropertyValue("--to-center-y")).toBe("102px");
    const css = readFileSync(join(root, "src/notch/notch.css"), "utf8");
    expect(css).toMatch(/\.notch-frame--vertical\.notch-frame--concealed \.notch--liquid \.notch__blob[\s\S]*?translateY\(var\(--to-center-y\)\)/);
  });

  it("a Gota em pé é a deitada com x e y trocados, com os ombros na borda", () => {
    const el = mount(<Notch shape="drop" snapshots={snaps} drop={{ width: 40, height: 200, shoulder: 10, edge: "left" }} />);
    const svg = el.querySelector(".notch__drop")!;
    expect([svg.getAttribute("width"), svg.getAttribute("height")]).toEqual(["40", "200"]);
    const fill = svg.querySelector(".notch__drop-fill")!;
    expect(fill.getAttribute("transform")).toBe("matrix(0 1 1 0 0 0)");
    const top = mount(<Notch shape="drop" snapshots={snaps} drop={{ width: 200, height: 40, shoulder: 10, edge: "top" }} />);
    expect(fill.getAttribute("d")).toBe(top.querySelector(".notch__drop-fill")!.getAttribute("d"));
    const right = mount(<Notch shape="drop" snapshots={snaps} drop={{ width: 40, height: 200, shoulder: 10, edge: "right" }} />);
    const bottom = mount(<Notch shape="drop" snapshots={snaps} drop={{ width: 200, height: 40, shoulder: 10, edge: "bottom" }} />);
    expect(right.querySelector(".notch__drop-fill")!.getAttribute("d")).toBe(
      bottom.querySelector(".notch__drop-fill")!.getAttribute("d"),
    );
  });

  it("a ordem escolhida vale no notch e no Cartão", () => {
    const order = ["grok", "claude"] as ProviderId[];
    const pill = mount(<Notch snapshots={snaps} order={order} />);
    expect([...pill.querySelectorAll("[data-provider]")].map((e) => e.getAttribute("data-provider"))).toEqual(["grok", "claude"]);
    const card = mount(<Notch shape="card" snapshots={snaps} order={order} />);
    expect([...card.querySelectorAll(".notch__row[data-provider]")].map((e) => e.getAttribute("data-provider"))).toEqual([
      "grok",
      "claude",
    ]);
  });
});
