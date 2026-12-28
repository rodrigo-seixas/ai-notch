import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { Notch } from "./Notch";

// Guarda do princípio VII (FR-012): fora de themeToCss.ts, nenhum arquivo da
// interface pode ter cor ou medida em px escrita à mão.
const root = join(__dirname, "..", "..");
const guarded = [
  "src/notch/notch.css",
  "src/notch/Notch.tsx",
  "src/notch/Ring.tsx",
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

describe("Notch", () => {
  it("mostra o ícone e o nome AI Notch", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement("div");
    act(() => createRoot(container).render(<Notch />));
    expect(container.textContent).toBe("AI Notch");
    expect(container.querySelector("img.notch__icon")).not.toBeNull();
  });
});
