mod commands;
// Playlist and search queries are wired to commands in later steps; drop this allow then.
#[allow(dead_code)]
mod db;
mod error;
mod library;
mod player;

use std::path::PathBuf;

use tauri::Manager;

/// Where Onda keeps its own files. Never next to the music.
pub struct AppPaths {
    pub db: PathBuf,
    /// Cover thumbnails, served to the UI through the asset protocol.
    pub covers: PathBuf,
}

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
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Onda draws its own title bar; a saved `decorated: true` must not
                // bring the native frame back.
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        - tauri_plugin_window_state::StateFlags::DECORATIONS,
                )
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let cache_dir = app.path().app_cache_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let paths = AppPaths {
                db: data_dir.join(db::FILE_NAME),
                covers: cache_dir.join("covers"),
            };
            std::fs::create_dir_all(&paths.covers)?;

            let conn = db::open(&paths.db)?;
            let folders = db::library::list_folders(&conn)?;
            let watch = db::settings::get_or(&conn, library::watcher::SETTING_WATCH, true)?;
            let volume = db::settings::get_or(
                &conn,
                player::engine::SETTING_VOLUME,
                player::engine::DEFAULT_VOLUME,
            )?;
            let restored = player::engine::restore(&conn);
            app.manage(player::engine::Engine::start(
                app.handle().clone(),
                volume,
                restored,
            ));

            // Catch up with changes made while Onda was closed.
            let folder_ids: Vec<i64> = folders.iter().map(|f| f.id).collect();
            let scanner = library::scanner::Scanner::new(paths.db.clone(), paths.covers.clone());
            scanner.enqueue(app.handle(), &folder_ids);
            app.manage(scanner);

            // After the scanner is managed: the watcher hands its changes to it.
            let watcher = library::watcher::FolderWatcher::new(app.handle().clone());
            watcher.sync(&folders, watch);
            app.manage(watcher);

            app.manage(db::Db::new(conn));
            app.manage(paths);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::library::pick_folder,
            commands::library::set_library_folder,
            commands::library::list_folders,
            commands::library::remove_folder,
            commands::library::rescan,
            commands::library::scan_status,
            commands::library::library_stats,
            commands::library::watch_status,
            commands::library::list_albums,
            commands::library::album,
            commands::library::list_artists,
            commands::library::list_tracks,
            commands::library::unassigned_tracks,
            commands::edits::track_editors,
            commands::edits::edit_tracks,
            commands::edits::album_editor,
            commands::edits::edit_album,
            commands::edits::pick_image,
            commands::edits::set_album_cover,
            commands::library::cover_dir,
            commands::playlists::list_playlists,
            commands::playlists::playlist,
            commands::playlists::create_playlist,
            commands::playlists::rename_playlist,
            commands::playlists::delete_playlist,
            commands::playlists::add_to_playlist,
            commands::playlists::remove_from_playlist,
            commands::playlists::move_in_playlist,
            commands::player::play,
            commands::player::play_next,
            commands::player::add_to_queue,
            commands::player::remove_from_queue,
            commands::player::move_in_queue,
            commands::player::clear_queue,
            commands::player::jump_to,
            commands::player::set_shuffle,
            commands::player::set_repeat,
            commands::player::queue_state,
            commands::player::save_queue_as_playlist,
            commands::player::toggle_playback,
            commands::player::seek,
            commands::player::next_track,
            commands::player::previous_track,
            commands::player::set_volume,
            commands::player::player_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
