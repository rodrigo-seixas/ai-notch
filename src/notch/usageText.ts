// Textos de estado, idade e reinício (specs/003-provedor-claude/contracts/provider-snapshot.md).
// Funções puras, com o "agora" injetado, para os testes não dependerem do relógio.
import { PROVIDER_NAMES, isCliProvider, isStarting } from "./provider";
import type { ProviderSnapshot, UsageWindow } from "./provider";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

const clock = (at: number) =>
  new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit" }).format(at);

const weekday = (at: number) =>
  new Intl.DateTimeFormat("pt-BR", { weekday: "long" }).format(at);

/// "agora", "3 min", "2 h".
export function age(fetchedAt: number, now: number): string {
  const diff = Math.max(0, now - fetchedAt);
  if (diff < MINUTE) return "agora";
  if (diff < HOUR) return `${Math.floor(diff / MINUTE)} min`;
  if (diff < 48 * HOUR) return `${Math.floor(diff / HOUR)} h`;
  return `${Math.floor(diff / (24 * HOUR))} d`;
}

/// Duração "2 h 15 min" / "40 min" / "menos de 1 min".
function duration(ms: number): string {
  const totalMin = Math.floor(ms / MINUTE);
  if (totalMin < 1) return "menos de 1 min";
  const h = Math.floor(totalMin / 60);
  const m = totalMin % 60;
  if (h === 0) return `${m} min`;
  return m === 0 ? `${h} h` : `${h} h ${m} min`;
}

/// Reinício curto, na linha do Cartão (spec 006): "reinicia 14:00".
export function shortResetText(resetsAt: number | null, now: number, expired = false): string {
  if (resetsAt === null) return "";
  if (expired) return `reiniciou ${clock(resetsAt)}`;
  const diff = resetsAt - now;
  if (diff <= 0) return "reiniciando";
  if (diff > 24 * HOUR) return `reinicia ${weekday(resetsAt).split("-")[0]} ${clock(resetsAt)}`;
  return `reinicia ${clock(resetsAt)}`;
}

/// Texto de reinício de uma janela.
/// `monthly`: cota do mês sem data informada (Copilot Free, spec 018).
export function resetText(resetsAt: number | null, now: number, expired = false, monthly = false): string {
  if (resetsAt === null) return monthly ? "reinicia no mês que vem" : "reinício não informado";
  const diff = resetsAt - now;
  if (expired) return `reiniciou às ${clock(resetsAt)}`;
  if (diff <= 0) return "reiniciando";
  if (diff > 24 * HOUR) return `reinicia ${weekday(resetsAt)} às ${clock(resetsAt)}`;
  return `reinicia em ${duration(diff)} (às ${clock(resetsAt)})`;
}

/// Percentual em texto: o valor informado, sem casas decimais desnecessárias.
export function percentText(percent: number): string {
  return `${Number.isInteger(percent) ? percent : percent.toFixed(1).replace(".", ",")}%`;
}

/// Percentual para desenhar (anel e barra): entre 0 e 100.
export function drawPercent(percent: number): number {
  return Math.min(100, Math.max(0, percent));
}

export type Band = "normal" | "warning" | "critical";

export function band(percent: number, warningAt: number, criticalAt: number): Band {
  if (percent >= criticalAt) return "critical";
  if (percent >= warningAt) return "warning";
  return "normal";
}

/// Texto curto dentro do notch quando não há anel.
export function notchText(s: ProviderSnapshot): string {
  if (isCliProvider(s.provider)) {
    // Codex e Grok só aparecem sem anel com login pendente ou esperando.
    const name = PROVIDER_NAMES[s.provider];
    return s.status === "backoff" ? `${name} aguardando` : name;
  }
  switch (s.status) {
    case "needsAuth":
      return "Login";
    case "error":
      return "Sem dados";
    case "backoff":
      return s.ring ? percentText(s.ring.percent) : "Aguardando";
    case "none":
      return s.noneReason === "nothingMeasured" ? "Sem medição" : "Claude não conectado";
    default:
      return s.ring ? percentText(s.ring.percent) : "Sem dados";
  }
}

/// Codex ou Grok aparecem no notch? Em `none` e em `error` sem leitura, não
/// (spec 005, FR-014; spec 012).
export function cliInNotch(s: ProviderSnapshot | null): boolean {
  if (!s) return false;
  return s.status === "ok" || s.status === "stale" || s.status === "backoff" || s.status === "needsAuth";
}

function needsAuthText(s: ProviderSnapshot, now: number): string {
  if (s.provider === "grok") {
    return s.fetchedAt === null
      ? "Entre no Grok (grok login no terminal) para ver seu consumo aqui."
      : `Lido há ${age(s.fetchedAt, now)}. Rode grok login no terminal para atualizar.`;
  }
  if (s.provider === "gemini") {
    return s.fetchedAt === null
      ? "Entre no Gemini (rode agy no terminal e faça o login) para ver seu consumo aqui."
      : `Lido há ${age(s.fetchedAt, now)}. Rode agy no terminal e entre de novo para atualizar.`;
  }
  if (s.provider === "copilot") {
    return s.fetchedAt === null
      ? "Entre no Copilot (rode copilot no terminal e use /login) para ver seu consumo aqui."
      : `Lido há ${age(s.fetchedAt, now)}. Rode copilot no terminal e use /login para atualizar.`;
  }
  if (s.provider === "codex") {
    return s.fetchedAt === null
      ? "Entre no Codex para ver seu consumo aqui."
      : `Lido há ${age(s.fetchedAt, now)}. Entre no Codex para atualizar.`;
  }
  // O AI Notch lê o login que o Claude Code guarda neste computador; conversar
  // no app ou no site do Claude não o renova (spec 017).
  return s.fetchedAt === null
    ? "O login do Claude Code neste computador venceu. Rode claude no terminal para renová-lo; o AI Notch lê de novo sozinho."
    : `Lido há ${age(s.fetchedAt, now)}. Rode claude no terminal para renovar o login; o AI Notch lê de novo sozinho.`;
}

function noneText(s: ProviderSnapshot): string {
  if (s.provider === "gemini") {
    if (s.noneReason === "notInstalled") {
      return "Gemini: não instalado. Instale o Antigravity CLI (agy) para ver o consumo aqui.";
    }
    return s.noneReason === "nothingMeasured"
      ? "O Antigravity não informou nenhuma cota do Gemini para esta conta."
      : s.noneReason === "notConnected"
        ? "Entre no Gemini (rode agy no terminal e faça o login) para ver seu consumo aqui."
        : "Lendo o consumo do Gemini...";
  }
  if (s.provider === "copilot") {
    if (s.noneReason === "notInstalled") {
      return "Copilot: não instalado. Instale o Copilot CLI para ver o consumo aqui.";
    }
    return s.noneReason === "nothingMeasured"
      ? "O Copilot não informou nenhuma cota com limite para esta conta."
      : s.noneReason === "notConnected"
        ? "Entre no Copilot (rode copilot no terminal e use /login) para ver seu consumo aqui."
        : "Lendo o consumo do Copilot...";
  }
  if (s.provider === "grok") {
    if (s.noneReason === "notInstalled") {
      return "Grok: não instalado. Instale o Grok Build para ver o consumo aqui.";
    }
    return s.noneReason === "nothingMeasured"
      ? "O Grok não informou um percentual de uso para esta conta."
      : s.noneReason === "notConnected"
        ? "Entre no Grok (grok login no terminal) para ver seu consumo aqui."
        : "Lendo o consumo do Grok...";
  }
  if (s.provider === "codex") {
    if (s.noneReason === "notInstalled") {
      return "Codex: não instalado. Instale o Codex CLI para ver o consumo aqui.";
    }
    return s.noneReason === "nothingMeasured"
      ? "O Codex não informou nenhum limite para esta conta."
      : s.noneReason === "notConnected"
        ? "Entre no Codex para ver seu consumo aqui."
        : "Lendo o consumo do Codex...";
  }
  return s.noneReason === "nothingMeasured"
    ? "O Claude não informou nenhuma janela de limite para esta conta."
    : "Entre no Claude Code para ver seu consumo aqui.";
}

/// Mensagem do rodapé do card.
export function footerText(s: ProviderSnapshot, now: number): string {
  const name = PROVIDER_NAMES[s.provider];
  switch (s.status) {
    case "ok":
      return s.fetchedAt === null ? "" : `Lido há ${age(s.fetchedAt, now)}`;
    case "stale":
      return s.fetchedAt === null
        ? "Não consegui atualizar"
        : `Dado de ${age(s.fetchedAt, now)} atrás: não consegui atualizar`;
    case "needsAuth":
      return needsAuthText(s, now);
    case "backoff":
      return s.retryAt === null
        ? `O ${name} pediu para esperar.`
        : `O ${name} pediu para esperar. Nova tentativa às ${clock(s.retryAt)}.`;
    case "error": {
      const min =
        s.nextAttemptAt === null ? 5 : Math.max(1, Math.ceil((s.nextAttemptAt - now) / MINUTE));
      return `Não consegui ler o consumo do ${name}. Nova tentativa em ${min} min.`;
    }
    case "none":
      return noneText(s);
  }
}

/// Linha da tela de Configurações (spec 003, FR-017; spec 005, FR-016).
export function settingsLine(s: ProviderSnapshot, now: number): string {
  const name = PROVIDER_NAMES[s.provider];
  if (isStarting(s)) return isCliProvider(s.provider) ? `${name}: lendo...` : "Claude: sem dados";
  const auth = isCliProvider(s.provider) ? "login necessário" : "login expirado";
  switch (s.status) {
    case "ok":
      return `${name}: conectado, lido há ${s.fetchedAt === null ? "agora" : age(s.fetchedAt, now)}`;
    case "stale":
      return `${name}: dado antigo (${s.fetchedAt === null ? "sem leitura" : age(s.fetchedAt, now)})`;
    case "needsAuth":
      return s.fetchedAt === null
        ? `${name}: ${auth}`
        : `${name}: ${auth} (dado de ${age(s.fetchedAt, now)})`;
    case "backoff":
      return s.retryAt === null ? `${name}: aguardando` : `${name}: aguardando (até ${clock(s.retryAt)})`;
    case "error":
      return `${name}: sem dados`;
    case "none":
      if (s.noneReason === "nothingMeasured") return `${name}: sem medição`;
      if (s.noneReason === "notInstalled") return `${name}: não instalado`;
      return `${name}: não conectado`;
  }
}

/// Janelas que o card mostra (as vazias já vêm descartadas do Rust).
export function cardWindows(s: ProviderSnapshot): UsageWindow[] {
  return s.status === "none" ? [] : s.windows;
}
