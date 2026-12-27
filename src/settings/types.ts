// Espelho de `SettingsView` em src-tauri/src/settings_window.rs
// (specs/002-notch-base/contracts/settings.md).
import type { ProviderSnapshot } from "../notch/provider";

export interface UpdateView {
  label: string;
  enabled: boolean;
}

export interface SettingsView {
  version: string;
  visible: boolean;
  scalePercent: number;
  canGrow: boolean;
  canShrink: boolean;
  isDefaultSize: boolean;
  autostart: boolean;
  warnings: string[];
  update: UpdateView | null;
  claude: ProviderSnapshot | null;
}

export const SETTINGS_CHANGED = "settings://changed";
