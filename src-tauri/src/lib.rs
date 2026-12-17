// The queries are wired to commands from step 4 on; drop these allows then.
#[allow(dead_code)]
mod db;
#[allow(dead_code)]
mod error;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance has to be the first plugin so a second launch exits
        // before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let conn = db::open(&dir.join(db::FILE_NAME))?;
            app.manage(db::Db::new(conn));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
