mod backup;
mod commands;
mod db;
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
            std::fs::create_dir_all(&data_dir)?;

            let db = db::Db::open(&data_dir.join("news-aggregator.sqlite3"))?;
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
            commands::export_data,
            commands::import_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
