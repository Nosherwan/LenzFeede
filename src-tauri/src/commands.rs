use std::time::{SystemTime, UNIX_EPOCH};

use tauri::State;

use crate::db::{articles, sources, Db};
use crate::error::AppResult;
use crate::feeds::http::{HttpClient, ReqwestClient};
use crate::feeds::{discover, fetch, google_news, parse, preview};
use crate::backup::{self, ExportSummary, ImportSummary};
use crate::models::{Article, ArticleQuery, PopularFeed, Preview, RefreshReport, Source};

pub struct AppState {
    pub db: Db,
    pub http: ReqwestClient,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

#[tauri::command]
pub async fn preview_source(state: State<'_, AppState>, url: String) -> AppResult<Preview> {
    preview::preview(&state.http, &url).await
}

#[tauri::command]
pub async fn add_source(state: State<'_, AppState>, url: String) -> AppResult<Source> {
    let discovered = discover::discover(&state.http, &url).await?;
    fetch::store_source(&state.db, discovered, now_ms())
}

#[tauri::command]
pub async fn popular_feeds(state: State<'_, AppState>) -> AppResult<Vec<PopularFeed>> {
    crate::feeds::popular::fetch_popular(&state.http).await
}

#[tauri::command]
pub fn get_sources(state: State<'_, AppState>) -> AppResult<Vec<Source>> {
    state.db.with(|conn| sources::list(conn))
}

#[tauri::command]
pub fn remove_source(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.with(|conn| sources::remove(conn, id))
}

#[tauri::command]
pub fn rename_source(state: State<'_, AppState>, id: i64, title: String) -> AppResult<Source> {
    state.db.with(|conn| sources::rename(conn, id, &title))
}

#[tauri::command]
pub fn get_articles(state: State<'_, AppState>, query: ArticleQuery) -> AppResult<Vec<Article>> {
    state.db.with(|conn| articles::list(conn, &query))
}

#[tauri::command]
pub fn get_article(state: State<'_, AppState>, id: i64) -> AppResult<Article> {
    state
        .db
        .with(|conn| articles::get(conn, id))?
        .ok_or_else(|| crate::error::AppError::NotFound("That article no longer exists.".to_string()))
}

#[tauri::command]
pub fn mark_read(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.with(|conn| articles::mark_read(conn, id))
}

#[tauri::command]
pub fn reorder_sources(state: State<'_, AppState>, ids: Vec<i64>) -> AppResult<()> {
    state.db.with(|conn| sources::reorder(conn, &ids))
}

#[tauri::command]
pub fn set_read(state: State<'_, AppState>, id: i64, read: bool) -> AppResult<()> {
    state.db.with(|conn| articles::set_read(conn, id, read))
}

#[tauri::command]
pub fn mark_all_read(state: State<'_, AppState>) -> AppResult<()> {
    state.db.with(|conn| articles::mark_all_read(conn))?;
    Ok(())
}

#[tauri::command]
pub fn mark_source_read(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    state.db.with(|conn| articles::mark_source_read(conn, id))?;
    Ok(())
}

#[tauri::command]
pub fn set_starred(state: State<'_, AppState>, id: i64, starred: bool) -> AppResult<()> {
    state.db.with(|conn| articles::set_starred(conn, id, starred))
}

#[tauri::command]
pub async fn refresh(state: State<'_, AppState>) -> AppResult<RefreshReport> {
    let source_list = state.db.with(|conn| sources::list(conn))?;
    let fetched = fetch::refresh_all(&state.http, &source_list).await;
    fetch::apply(&state.db, fetched, now_ms())
}

#[tauri::command]
pub fn clear_data(state: State<'_, AppState>) -> AppResult<()> {
    state.db.clear()
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn export_data(state: State<'_, AppState>, path: String) -> AppResult<ExportSummary> {
    backup::export_to_path(&state.db, std::path::Path::new(&path), now_ms())
}

#[tauri::command]
pub fn import_data(state: State<'_, AppState>, path: String) -> AppResult<ImportSummary> {
    backup::import_from_path(&state.db, std::path::Path::new(&path), now_ms())
}

/// Lazy fallback for cards whose feed carries no image. Google News links are
/// resolved to the publisher first; fetching the Google News shell itself only
/// yields Google branding.
#[tauri::command]
pub async fn og_image(
    state: State<'_, AppState>,
    id: i64,
    url: String,
) -> AppResult<Option<String>> {
    let target = if google_news::is_google_news_url(&url) {
        match google_news::resolve(&state.http, &url).await {
            Some(target) => target,
            None => return Ok(None),
        }
    } else {
        url
    };

    let response = state.http.get_page(&target).await?;
    if !(200..=299).contains(&response.status) {
        return Ok(None);
    }

    let image = parse::article_image(&response.body, &response.final_url);
    if let Some(image) = &image {
        state
            .db
            .with(|conn| articles::set_image_if_missing(conn, id, image))?;
    }
    Ok(image)
}
