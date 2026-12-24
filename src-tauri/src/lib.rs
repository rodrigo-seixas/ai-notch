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
        .setup(|app| {
            tray::create(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o AI Notch");
}
