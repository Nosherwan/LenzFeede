mod backup;
mod commands;
mod db;
mod migrate;
mod error;
mod feeds;
mod models;

use tauri::Manager;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            migrate::legacy_data_dir(&data_dir)?;
            #[cfg(target_os = "macos")]
            if let Ok(home) = app.path().home_dir() {
                migrate::legacy_webkit_store(&home);
            }
            std::fs::create_dir_all(&data_dir)?;

            let db = db::Db::open(&data_dir.join(migrate::DB_FILE))?;
            let http = feeds::http::ReqwestClient::new()?;

            app.manage(AppState { db, http });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::preview_source,
            commands::add_source,
            commands::popular_feeds,
            commands::get_sources,
            commands::remove_source,
            commands::rename_source,
            commands::get_articles,
            commands::get_article,
            commands::mark_read,
            commands::mark_all_read,
            commands::reorder_sources,
            commands::set_read,
            commands::mark_source_read,
            commands::set_starred,
            commands::refresh,
            commands::og_image,
            commands::clear_data,
            commands::quit_app,
            commands::export_data,
            commands::import_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
