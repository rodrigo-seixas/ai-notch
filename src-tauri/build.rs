// Os comandos do app são declarados no manifesto para cada janela receber só
// os seus (capabilities/default.json e capabilities/settings.json). Sem isso,
// todo comando valeria para todas as janelas.
fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "get_notch_state",
            "set_scale",
            "set_card_open",
            "get_settings",
            "set_notch_visible",
            "change_size",
            "set_autostart",
            "install_update",
            "get_provider_snapshots",
            "set_revealed",
            "set_visibility_mode",
            "set_effect",
            "set_rest_opacity",
            "set_shape",
            "set_week_ring",
            "set_notch_providers",
            "set_auto_update",
            "set_hide_in_fullscreen",
            "set_scale_exact",
            "open_policy_link",
            "set_shortcut",
            "clear_shortcut",
            "pause_shortcut",
            "resume_shortcut",
        ]),
    ))
    .expect("falha ao gerar o manifesto do app");
}
