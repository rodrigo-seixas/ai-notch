// Retrato do provedor que o Rust envia (specs/003-provedor-claude/contracts/provider-snapshot.md).
// Nunca tem token, e-mail ou identificador de conta.
export type ProviderStatus = "ok" | "stale" | "needsAuth" | "backoff" | "error" | "none";

export interface UsageWindow {
  id: string;
  label: string;
  percent: number;
  resetsAt: number | null;
  /** A janela reiniciou depois da leitura: o número antigo não vale e aparece "—". */
  expired: boolean;
}

export interface ProviderSnapshot {
  provider: "claude";
  status: ProviderStatus;
  noneReason: "notConnected" | "nothingMeasured" | null;
  ring: { label: string; percent: number; expired: boolean } | null;
  windows: UsageWindow[];
  plan: string | null;
  fetchedAt: number | null;
  retryAt: number | null;
  nextAttemptAt: number | null;
}

export const PROVIDER_CHANGED = "provider://changed";
