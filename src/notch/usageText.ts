// Textos de estado, idade e reinício (specs/003-provedor-claude/contracts/provider-snapshot.md).
// Funções puras, com o "agora" injetado, para os testes não dependerem do relógio.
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

/// Texto de reinício de uma janela.
export function resetText(resetsAt: number | null, now: number, expired = false): string {
  if (resetsAt === null) return "reinício não informado";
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

/// Mensagem do rodapé do card.
export function footerText(s: ProviderSnapshot, now: number): string {
  switch (s.status) {
    case "ok":
      return s.fetchedAt === null ? "" : `Lido há ${age(s.fetchedAt, now)}`;
    case "stale":
      return s.fetchedAt === null
        ? "Não consegui atualizar"
        : `Dado de ${age(s.fetchedAt, now)} atrás: não consegui atualizar`;
    case "needsAuth":
      return s.fetchedAt === null
        ? "Login do Claude expirado. Abra o Claude Code para entrar de novo."
        : `Lido há ${age(s.fetchedAt, now)}. Abra o Claude Code para atualizar.`;
    case "backoff":
      return s.retryAt === null
        ? "O Claude pediu para esperar."
        : `O Claude pediu para esperar. Nova tentativa às ${clock(s.retryAt)}.`;
    case "error": {
      const min =
        s.nextAttemptAt === null ? 5 : Math.max(1, Math.ceil((s.nextAttemptAt - now) / MINUTE));
      return `Não consegui ler o consumo do Claude. Nova tentativa em ${min} min.`;
    }
    case "none":
      return s.noneReason === "nothingMeasured"
        ? "O Claude não informou nenhuma janela de limite para esta conta."
        : "Entre no Claude Code para ver seu consumo aqui.";
  }
}

/// Linha da tela de Configurações (FR-017).
export function settingsLine(s: ProviderSnapshot | null, now: number): string {
  if (!s) return "Claude: sem dados";
  switch (s.status) {
    case "ok":
      return `Claude: conectado, lido há ${s.fetchedAt === null ? "agora" : age(s.fetchedAt, now)}`;
    case "stale":
      return `Claude: dado antigo (${s.fetchedAt === null ? "sem leitura" : age(s.fetchedAt, now)})`;
    case "needsAuth":
      return s.fetchedAt === null
        ? "Claude: login expirado"
        : `Claude: login expirado (dado de ${age(s.fetchedAt, now)})`;
    case "backoff":
      return s.retryAt === null ? "Claude: aguardando" : `Claude: aguardando (até ${clock(s.retryAt)})`;
    case "error":
      return "Claude: sem dados";
    case "none":
      return s.noneReason === "nothingMeasured" ? "Claude: sem medição" : "Claude: não conectado";
  }
}

/// Janelas que o card mostra (as vazias já vêm descartadas do Rust).
export function cardWindows(s: ProviderSnapshot): UsageWindow[] {
  return s.status === "none" ? [] : s.windows;
}
