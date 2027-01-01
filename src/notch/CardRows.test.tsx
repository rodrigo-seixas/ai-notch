import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { NOW, codexSnapshot, okSnapshot } from "./fixtures";
import { Notch } from "./Notch";
import type { ProviderSnapshot } from "./provider";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function card(snapshots: ProviderSnapshot[]) {
  const el = document.createElement("div");
  act(() => createRoot(el).render(<Notch shape="card" snapshots={snapshots} now={NOW} />));
  return el;
}

const rows = (el: HTMLElement) => [...el.querySelectorAll<HTMLElement>(".notch__row")];

describe("Cartão (spec 006, história 2)", () => {
  it("uma linha por IA com anel, nome, percentual e reinício", () => {
    const el = card([okSnapshot, codexSnapshot]);
    expect(el.querySelector(".notch--card")).not.toBeNull();
    const [claude, codex] = rows(el);
    expect(rows(el)).toHaveLength(2);
    expect(claude.getAttribute("data-provider")).toBe("claude");
    expect(claude.querySelector(".ring__text")!.textContent).toBe("37%");
    expect(claude.querySelector(".notch__row-name")!.textContent).toBe("Claude");
    // Janela de 5 h que reinicia em 2 h 15 min: formato curto "reinicia HH:MM".
    expect(claude.querySelector(".notch__row-reset")!.textContent).toMatch(/^reinicia \d{2}:\d{2}$/);
    expect(codex.getAttribute("data-provider")).toBe("codex");
    expect(codex.querySelector(".ring__text")!.textContent).toBe("51%");
    // Reinício em 8 dias: com o dia da semana.
    expect(codex.querySelector(".notch__row-reset")!.textContent).toMatch(/^reinicia \S+ \d{2}:\d{2}$/);
  });

  it("uma IA só: uma linha", () => {
    expect(rows(card([okSnapshot]))).toHaveLength(1);
  });

  it("sem IA: o nome do app", () => {
    const el = card([]);
    expect(rows(el)).toHaveLength(1);
    expect(el.textContent).toBe("AI Notch");
  });

  it("sem leitura nunca mostra 0%: mostra o estado (princípio III)", () => {
    const login: ProviderSnapshot = {
      ...codexSnapshot,
      status: "needsAuth",
      ring: null,
      windows: [],
      fetchedAt: null,
    };
    const el = card([{ ...okSnapshot, status: "needsAuth", ring: null, windows: [], fetchedAt: null }, login]);
    const [claude, codex] = rows(el);
    expect(claude.textContent).not.toContain("0%");
    // Spec 017: só o "!", com o estado no rótulo; o card explica.
    expect(claude.querySelector('[role="img"].notch__status[role="img"]')).not.toBeNull();
    expect(claude.querySelector(".notch__status")!.textContent).toBe("!");
    expect(codex.textContent).not.toContain("0%");
    expect(codex.querySelector(".notch__row-reset")).toBeNull();
  });

  it("janela que já reiniciou: anel com — e 'reiniciou HH:MM'", () => {
    const expired: ProviderSnapshot = {
      ...okSnapshot,
      status: "stale",
      ring: { ...okSnapshot.ring!, expired: true },
      windows: okSnapshot.windows.map((w, i) =>
        i === 0 ? { ...w, expired: true, resetsAt: NOW - 60_000 } : w,
      ),
    };
    const [claude] = rows(card([expired]));
    expect(claude.querySelector(".ring__text")!.textContent).toBe("—");
    expect(claude.querySelector(".notch__row-reset")!.textContent).toMatch(/^reiniciou \d{2}:\d{2}$/);
  });
});
