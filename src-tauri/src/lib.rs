use std::sync::Mutex;

use tauri::Manager;

mod notch_window;
mod placement;
mod preferences;
mod theme;
mod tray;
mod update;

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
        .invoke_handler(tauri::generate_handler![notch_window::get_notch_state])
        .setup(|app| {
            let installed = app.package_info().version.clone();
            app.manage(update::UpdateRuntime::new(
                installed,
                update::Schedule::default(),
            ));
            let notch = notch_window::load_runtime(app.handle());
            let state = notch.state();
            let visible = notch.prefs.visible;
            app.manage(Mutex::new(notch));
            tray::create(app.handle())?;
            notch_window::create(app.handle(), &state, visible)?;
            update::spawn_loop(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o AI Notch");
}
