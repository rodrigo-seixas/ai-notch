// Retrato de cada provedor que o Rust envia
// (specs/003-provedor-claude/contracts/provider-snapshot.md e
// specs/005-provedor-codex/contracts/provider-snapshot.md).
// Nunca tem token, e-mail ou identificador de conta.
export type ProviderStatus = "ok" | "stale" | "needsAuth" | "backoff" | "error" | "none";

// O Grok é lido desde a spec 012, o Copilot desde a 018 e o Gemini desde a
// 019. As formas mostram todas, sem "+N" (spec 019, FR-010).
export type ProviderId = "claude" | "codex" | "copilot" | "grok" | "gemini";

export interface UsageWindow {
  id: string;
  label: string;
  percent: number;
  resetsAt: number | null;
  /** A janela reiniciou depois da leitura: o número antigo não vale e aparece "—". */
  expired: boolean;
}

export interface ProviderSnapshot {
  provider: ProviderId;
  status: ProviderStatus;
  /** `none` com motivo nulo: ainda não houve a primeira tentativa. */
  noneReason: "notConnected" | "nothingMeasured" | "notInstalled" | null;
  ring: { label: string; percent: number; expired: boolean } | null;
  /** Anel de fora, mais fino: a semana em volta da sessão (spec 013).
   * Ausente vale `null` (retratos de testes e de versões antigas). */
  outerRing?: { label: string; percent: number; expired: boolean } | null;
  windows: UsageWindow[];
  plan: string | null;
  fetchedAt: number | null;
  retryAt: number | null;
  nextAttemptAt: number | null;
  /** IA sem login há mais que o tempo do tema: fora do notch (spec 011).
   * Ausente vale `false` (retratos de testes e de versões antigas). */
  hidden?: boolean;
}

export const PROVIDER_CHANGED = "provider://changed";

/** Ordem dos anéis, do card e das Configurações (spec 005, FR-014; spec 012). */
export const PROVIDER_ORDER: ProviderId[] = ["claude", "codex", "grok", "copilot", "gemini"];

/** IAs lidas por um CLI oficial (Codex, spec 005; Grok, spec 012; Copilot,
 * spec 018; Gemini, spec 019): só aparecem no notch quando têm algo a mostrar. */
export function isCliProvider(id: ProviderId): boolean {
  return id !== "claude";
}

export const PROVIDER_NAMES: Record<ProviderId, string> = {
  claude: "Claude",
  codex: "Codex",
  copilot: "Copilot",
  grok: "Grok",
  gemini: "Gemini",
};

/** Ainda não houve a primeira tentativa de leitura. */
export function isStarting(s: ProviderSnapshot): boolean {
  return s.status === "none" && s.noneReason === null;
}

/** Troca só o retrato do provedor que mudou, mantendo a ordem. */
export function mergeSnapshot(list: ProviderSnapshot[], next: ProviderSnapshot): ProviderSnapshot[] {
  const others = list.filter((s) => s.provider !== next.provider);
  return [...others, next].sort(
    (a, b) => PROVIDER_ORDER.indexOf(a.provider) - PROVIDER_ORDER.indexOf(b.provider),
  );
}

/** Retrato de um provedor, se já houve tentativa. */
export function find(list: ProviderSnapshot[], id: ProviderId): ProviderSnapshot | null {
  const s = list.find((x) => x.provider === id);
  return s && !isStarting(s) ? s : null;
}
