import { describe, expect, it } from "vitest";
import type { ProviderSnapshot } from "./provider";
import { NOW, okSnapshot } from "./fixtures";
import {
  age,
  band,
  drawPercent,
  footerText,
  notchText,
  percentText,
  resetText,
  settingsLine,
} from "./usageText";

const MIN = 60_000;


const clock = (at: number) =>
  new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit" }).format(at);

describe("textos de consumo", () => {
  it("idade em agora, minutos e horas", () => {
    expect(age(NOW - 20_000, NOW)).toBe("agora");
    expect(age(NOW - 3 * MIN, NOW)).toBe("3 min");
    expect(age(NOW - 125 * MIN, NOW)).toBe("2 h");
    expect(age(NOW - 47 * 60 * MIN, NOW)).toBe("47 h");
    expect(age(NOW - 72 * 60 * MIN, NOW)).toBe("3 d");
  });

  it("reinício relativo e absoluto, passado, nulo e acima de 24 h", () => {
    expect(resetText(NOW + 135 * MIN, NOW)).toBe(`reinicia em 2 h 15 min (às ${clock(NOW + 135 * MIN)})`);
    expect(resetText(NOW + 40 * MIN, NOW)).toBe(`reinicia em 40 min (às ${clock(NOW + 40 * MIN)})`);
    expect(resetText(NOW - MIN, NOW)).toBe("reiniciando");
    expect(resetText(null, NOW)).toBe("reinício não informado");
    expect(resetText(NOW + 3 * 24 * 60 * MIN, NOW)).toMatch(/^reinicia .+ às \d{2}:\d{2}$/);
  });

  it("percentual em texto mostra o valor informado; o desenho fica entre 0 e 100", () => {
    expect(percentText(37)).toBe("37%");
    expect(percentText(81.5)).toBe("81,5%");
    expect(percentText(104)).toBe("104%");
    expect(drawPercent(104)).toBe(100);
    expect(drawPercent(-2)).toBe(0);
  });

  it("faixas: abaixo de 70 normal, 70 a 89 atenção, 90 ou mais crítico", () => {
    expect(band(69.9, 70, 90)).toBe("normal");
    expect(band(70, 70, 90)).toBe("warning");
    expect(band(89.9, 70, 90)).toBe("warning");
    expect(band(90, 70, 90)).toBe("critical");
  });

  it("texto de cada estado no notch, no card e nas Configurações", () => {
    const s = (patch: Partial<ProviderSnapshot>): ProviderSnapshot => ({ ...okSnapshot, ...patch });
    expect(notchText(okSnapshot)).toBe("37%");
    expect(footerText(okSnapshot, NOW)).toBe("Lido há 3 min");
    expect(settingsLine(okSnapshot, NOW)).toBe("Claude: conectado, lido há 3 min");

    const stale = s({ status: "stale", fetchedAt: NOW - 20 * MIN });
    expect(footerText(stale, NOW)).toBe("Dado de 20 min atrás: não consegui atualizar");
    expect(settingsLine(stale, NOW)).toBe("Claude: dado antigo (20 min)");

    // Login vencido sem nenhuma leitura guardada: só a mensagem.
    const auth = s({ status: "needsAuth", ring: null, windows: [], fetchedAt: null });
    expect(notchText(auth)).toBe("Login");
    expect(footerText(auth, NOW)).toBe(
      "O login do Claude Code neste computador venceu. Rode claude no terminal para renová-lo; o AI Notch lê de novo sozinho.",
    );
    expect(settingsLine(auth, NOW)).toBe("Claude: login expirado");

    // Com a última leitura (v0.3.1): idade do dado e o que fazer.
    const authOld = s({ status: "needsAuth", fetchedAt: NOW - 3 * 60 * MIN });
    expect(footerText(authOld, NOW)).toBe("Lido há 3 h. Rode claude no terminal para renovar o login; o AI Notch lê de novo sozinho.");
    expect(settingsLine(authOld, NOW)).toBe("Claude: login expirado (dado de 3 h)");

    const backoff = s({ status: "backoff", retryAt: NOW + 20 * MIN });
    expect(footerText(backoff, NOW)).toBe(
      `O Claude pediu para esperar. Nova tentativa às ${clock(NOW + 20 * MIN)}.`,
    );
    expect(settingsLine(backoff, NOW)).toBe(`Claude: aguardando (até ${clock(NOW + 20 * MIN)})`);

    const error = s({ status: "error", ring: null, windows: [], fetchedAt: null, nextAttemptAt: NOW + 5 * MIN });
    expect(notchText(error)).toBe("Sem dados");
    expect(footerText(error, NOW)).toBe("Não consegui ler o consumo do Claude. Nova tentativa em 5 min.");

    const notConnected = s({ status: "none", noneReason: "notConnected", ring: null, windows: [] });
    expect(notchText(notConnected)).toBe("Claude não conectado");
    expect(footerText(notConnected, NOW)).toBe("Entre no Claude Code para ver seu consumo aqui.");
    expect(settingsLine(notConnected, NOW)).toBe("Claude: não conectado");

    const nothing = s({ status: "none", noneReason: "nothingMeasured", ring: null, windows: [] });
    expect(notchText(nothing)).toBe("Sem medição");
    expect(footerText(nothing, NOW)).toBe(
      "O Claude não informou nenhuma janela de limite para esta conta.",
    );
    expect(settingsLine(nothing, NOW)).toBe("Claude: sem medição");
    expect(settingsLine(s({ status: "none", noneReason: null, ring: null }), NOW)).toBe(
      "Claude: sem dados",
    );
  });
});
