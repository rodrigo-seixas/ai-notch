import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { UsageCard } from "./UsageCard";
import type { ProviderSnapshot } from "./provider";
import { okSnapshot } from "./fixtures";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const NOW = Date.UTC(2026, 11, 27, 15, 0, 0);

function card(patch: Partial<ProviderSnapshot> = {}) {
  const container = document.createElement("div");
  act(() =>
    createRoot(container).render(
      <UsageCard
        snapshot={{ ...okSnapshot, ...patch }}
        now={NOW}
        warningAt={70}
        criticalAt={90}
        hidden={false}
      />,
    ),
  );
  return container;
}

describe("card de detalhes", () => {
  it("uma linha por janela, com percentual, barra e reinício", () => {
    const el = card();
    const rows = el.querySelectorAll(".usage-card__row");
    expect(rows).toHaveLength(2);
    expect(rows[0].textContent).toContain("Sessão atual (5 h)");
    expect(rows[0].textContent).toContain("37%");
    expect(rows[0].textContent).toContain("reinicia em 2 h 15 min");
    expect(rows[0].querySelector("[role=progressbar]")!.getAttribute("aria-valuenow")).toBe("37");
    expect(rows[1].textContent).toContain("Semana");
  });

  it("rodapé com idade e plano", () => {
    const el = card();
    expect(el.querySelector(".usage-card__footer")!.textContent).toBe("Lido há 3 minPlano Max");
  });

  it("janela sem reinício diz que não foi informado", () => {
    const el = card({
      windows: [{ id: "five_hour", label: "Sessão atual (5 h)", percent: 10, resetsAt: null, expired: false }],
    });
    expect(el.textContent).toContain("reinício não informado");
  });

  it("estado sem dados mostra só a mensagem, sem linhas", () => {
    const el = card({ status: "none", noneReason: "notConnected", ring: null, windows: [], plan: null });
    expect(el.querySelectorAll(".usage-card__row")).toHaveLength(0);
    expect(el.textContent).toContain("Entre no Claude Code para ver seu consumo aqui.");
  });

  it("nunca mostra nada parecido com e-mail ou token", () => {
    const text = card().textContent ?? "";
    expect(text).not.toMatch(/@/);
    expect(text).not.toMatch(/sk-ant/);
  });

  it("login vencido: janelas antigas esmaecidas, — na que reiniciou e o que fazer", () => {
    const el = card({
      status: "needsAuth",
      fetchedAt: NOW - 2 * 60 * 60_000,
      windows: [
        {
          id: "five_hour",
          label: "Sessão atual (5 h)",
          percent: 37,
          resetsAt: NOW - 60_000,
          expired: true,
        },
        { id: "seven_day", label: "Semana", percent: 12, resetsAt: NOW + 3 * 86_400_000, expired: false },
      ],
    });
    expect(el.querySelector(".usage-card__list--dimmed")).not.toBeNull();
    const rows = el.querySelectorAll(".usage-card__row");
    expect(rows[0].querySelector(".usage-card__percent")!.textContent).toBe("—");
    expect(rows[0].textContent).toContain("reiniciou às");
    expect(rows[0].querySelector("[role=progressbar]")!.getAttribute("aria-valuetext")).toBe(
      "sem dado atual",
    );
    expect(rows[1].querySelector(".usage-card__percent")!.textContent).toBe("12%");
    expect(el.textContent).toContain("Lido há 2 h. Rode claude no terminal para renovar o login; o AI Notch lê de novo sozinho.");
  });
});

describe("ícone oficial no título do card (spec 010)", () => {
  it("o título tem o ícone decorativo e continua dizendo só o nome", async () => {
    const el = document.createElement("div");
    const r = createRoot(el);
    await act(async () =>
      r.render(<UsageCard snapshot={okSnapshot} now={NOW} warningAt={70} criticalAt={90} hidden={false} />),
    );
    const title = el.querySelector(".usage-card__title")!;
    expect(title.querySelector('[data-logo="claude"]')!.getAttribute("aria-hidden")).toBe("true");
    expect(title.textContent).toBe("Claude");
    r.unmount();
  });
});
