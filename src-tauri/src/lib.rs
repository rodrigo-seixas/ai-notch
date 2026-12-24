use tauri::Manager;

mod tray;
mod update;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Precisa ser o primeiro plugin: uma segunda execução só avisa a
        // instância que já está aberta e encerra (FR-007; research.md R3).
        // Por enquanto não há nada para mostrar; na spec 002 o callback
        // vai exibir o notch.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let installed = app.package_info().version.clone();
            app.manage(update::UpdateRuntime::new(
                installed,
                update::Schedule::default(),
            ));
            tray::create(app.handle())?;
            update::spawn_loop(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o AI Notch");
}
