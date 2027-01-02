import React from "react";
import ReactDOM from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Settings, type SettingsApi } from "./Settings";
import { SETTINGS_CHANGED, type SettingsView } from "./types";
import "./settings.css";

// O menu de contexto do navegador (Voltar, Atualizar, Imprimir...) não faz
// sentido num app; o WebView2 mostra esse menu se a página não o bloquear.
document.addEventListener("contextmenu", (event) => event.preventDefault());

const api: SettingsApi = {
  load: () => invoke<SettingsView>("get_settings"),
  setVisible: (visible) => invoke<SettingsView>("set_notch_visible", { visible }),
  changeSize: (steps) => invoke<SettingsView>("change_size", { steps }),
  setAutostart: (enabled) => invoke<SettingsView>("set_autostart", { enabled }),
  setAutoUpdate: (enabled) => invoke<SettingsView>("set_auto_update", { enabled }),
  setHideInFullscreen: (enabled) => invoke<SettingsView>("set_hide_in_fullscreen", { enabled }),
  installUpdate: () => invoke<SettingsView>("install_update"),
  setVisibilityMode: (mode) => invoke<SettingsView>("set_visibility_mode", { mode }),
  setEffect: (effect) => invoke<SettingsView>("set_effect", { effect }),
  setRestOpacity: (percent) => invoke<SettingsView>("set_rest_opacity", { percent }),
  setShape: (shape) => invoke<SettingsView>("set_shape", { shape }),
  setWeekRing: (style) => invoke<SettingsView>("set_week_ring", { style }),
  setNotchProviders: (list) => invoke<SettingsView>("set_notch_providers", { list }),
  setScaleExact: (scale) => invoke<SettingsView>("set_scale_exact", { scale }),
  openPolicyLink: (kind) => invoke<void>("open_policy_link", { kind }),
  closeWindow: () => getCurrentWindow().destroy(),
  onCloseRequested: (handler) => {
    // O X vale como Cancelar: a tela desfaz e fecha (spec 008, FR-006).
    const unlisten = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault();
      handler();
    });
    return () => void unlisten.then((stop) => stop());
  },
  setShortcut: (shortcut) => invoke<SettingsView>("set_shortcut", { shortcut }),
  clearShortcut: () => invoke<SettingsView>("clear_shortcut"),
  onChanged: (apply) => {
    const unlisten = listen<SettingsView>(SETTINGS_CHANGED, (event) => apply(event.payload));
    return () => void unlisten.then((stop) => stop());
  },
};

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Settings api={api} />
  </React.StrictMode>,
);
