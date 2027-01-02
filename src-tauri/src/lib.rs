use std::sync::Mutex;

use tauri::Manager;

mod autostart;
mod claude;
mod cli_rpc;
mod codex;
mod copilot;
mod fullscreen;
mod gemini;
mod grok;
mod notch_window;
mod placement;
mod preferences;
mod provider;
mod providers;
mod settings_window;
mod shortcut;
mod theme;
mod tray;
mod update;
mod window_region;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Precisa ser o primeiro plugin: uma segunda execução só avisa a
        // instância que já está aberta e encerra (FR-007; research.md R3).
        // O callback mostra o notch, caso esteja escondido (spec 002, FR-005).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            notch_window::on_second_instance(app);
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            notch_window::get_notch_state,
            notch_window::set_scale,
            notch_window::set_card_open,
            notch_window::set_revealed,
            settings_window::get_settings,
            settings_window::set_notch_visible,
            settings_window::change_size,
            settings_window::set_autostart,
            settings_window::install_update,
            settings_window::set_visibility_mode,
            settings_window::set_effect,
            settings_window::set_rest_opacity,
            settings_window::set_shape,
            settings_window::set_week_ring,
            settings_window::set_notch_providers,
            settings_window::set_auto_update,
            settings_window::set_hide_in_fullscreen,
            settings_window::set_scale_exact,
            settings_window::open_policy_link,
            settings_window::set_shortcut,
            settings_window::clear_shortcut,
            settings_window::pause_shortcut,
            settings_window::resume_shortcut,
            providers::get_provider_snapshots
        ])
        .setup(|app| {
            let installed = app.package_info().version.clone();
            app.manage(update::UpdateRuntime::new(
                installed,
                update::Schedule::default(),
            ));
            let runtime = notch_window::load_runtime(app.handle());
            // Tempo do "!" da IA sem login, do tema (spec 011).
            let hide_after = runtime.loaded.theme.usage.disconnected_hide_ms();
            app.manage(Mutex::new(runtime));
            app.manage(shortcut::ShortcutRuntime::default());
            let providers = providers::Providers::load(app.handle());
            providers.set_hide_after(hide_after);
            app.manage(providers);
            autostart::apply_first_run(app.handle());
            tray::create(app.handle())?;
            notch_window::create(app.handle())?;
            notch_window::start_shortcut(app.handle());
            update::spawn_loop(app.handle().clone());
            providers::spawn_loop(app.handle().clone());
            fullscreen::spawn_loop(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o AI Notch");
}
