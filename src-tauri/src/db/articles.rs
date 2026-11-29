use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{AppError, AppResult};
use crate::feeds::parse::ParsedEntry;
use crate::models::{Article, ArticleFilter, ArticleQuery, FeedProvider};

const LIST_COLUMNS: &str = "a.id, a.source_id, s.title AS source_title, a.title, a.link, \
    a.summary, NULL AS content, a.image_url, a.published_at, a.read, a.starred, \
    s.provider AS source_provider";

const DETAIL_COLUMNS: &str = "a.id, a.source_id, s.title AS source_title, a.title, a.link, \
    a.summary, a.content, a.image_url, a.published_at, a.read, a.starred, \
    s.provider AS source_provider";

const UPSERT: &str = "INSERT INTO articles \
    (source_id, external_id, title, link, summary, content, image_url, published_at, fetched_at) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
    ON CONFLICT (source_id, external_id) DO UPDATE SET \
        title = excluded.title, \
        link = excluded.link, \
        summary = excluded.summary, \
        content = excluded.content, \
        image_url = COALESCE(excluded.image_url, articles.image_url), \
        published_at = COALESCE(excluded.published_at, articles.published_at), \
        fetched_at = excluded.fetched_at";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Article> {
    Ok(Article {
        id: row.get(0)?,
        source_id: row.get(1)?,
        source_title: row.get(2)?,
        title: row.get(3)?,
        link: row.get(4)?,
        summary: row.get(5)?,
        content: row.get(6)?,
        image_url: row.get(7)?,
        published_at: row.get(8)?,
        read: row.get(9)?,
        starred: row.get(10)?,
        source_provider: FeedProvider::from_db(&row.get::<_, String>(11)?),
    })
}

/// Insert new entries and refresh existing ones without touching read/starred.
pub fn upsert_many(
    conn: &Connection,
    source_id: i64,
    entries: &[ParsedEntry],
    fetched_at: i64,
) -> AppResult<usize> {
    let mut stmt = conn.prepare(UPSERT)?;
    for entry in entries {
        stmt.execute(params![
            source_id,
            entry.external_id,
            entry.title,
            entry.link,
            entry.summary,
            entry.content,
            entry.image_url,
            entry.published_at,
            fetched_at,
        ])?;
    }
    Ok(entries.len())
}

pub fn list(conn: &Connection, query: &ArticleQuery) -> AppResult<Vec<Article>> {
    let filter_clause = match query.filter.unwrap_or_default() {
        ArticleFilter::All => "",
        ArticleFilter::Unread => " AND a.read = 0",
        ArticleFilter::Starred => " AND a.starred = 1",
        ArticleFilter::Read => " AND a.read = 1",
    };

    let sql = format!(
        "SELECT {LIST_COLUMNS} FROM articles a JOIN sources s ON s.id = a.source_id \
         WHERE (?1 IS NULL OR a.source_id = ?1){filter_clause} \
         ORDER BY COALESCE(a.published_at, a.fetched_at) DESC, a.id DESC"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![query.source_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Option<Article>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT {DETAIL_COLUMNS} FROM articles a JOIN sources s ON s.id = a.source_id \
                 WHERE a.id = ?1"
            ),
            [id],
            from_row,
        )
        .optional()?)
}

/// Persist a lazily discovered og:image without overwriting a stored one.
pub fn set_image_if_missing(conn: &Connection, id: i64, image_url: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE articles SET image_url = ?2 WHERE id = ?1 AND image_url IS NULL",
        params![id, image_url],
    )?;
    Ok(())
}

pub fn mark_all_read(conn: &Connection) -> AppResult<usize> {
    let changed = conn.execute("UPDATE articles SET read = 1 WHERE read = 0", [])?;
    Ok(changed)
}

pub fn mark_source_read(conn: &Connection, source_id: i64) -> AppResult<usize> {
    let changed = conn.execute(
        "UPDATE articles SET read = 1 WHERE source_id = ?1 AND read = 0",
        [source_id],
    )?;
    Ok(changed)
}

pub fn set_read(conn: &Connection, id: i64, read: bool) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE articles SET read = ?2 WHERE id = ?1",
        params![id, read],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("That article no longer exists.".to_string()));
    }
    Ok(())
}

pub fn mark_read(conn: &Connection, id: i64) -> AppResult<()> {
    set_read(conn, id, true)
}

pub fn set_starred(conn: &Connection, id: i64, starred: bool) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE articles SET starred = ?2 WHERE id = ?1",
        params![id, starred],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("That article no longer exists.".to_string()));
    }
    Ok(())
}

