use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{AppError, AppResult};
use crate::feeds::discover::Discovered;
use crate::models::{FeedProvider, Source};

const SELECT: &str = "SELECT s.id, s.title, s.feed_url, s.site_url, s.added_at, s.provider, \
    (SELECT COUNT(*) FROM articles a WHERE a.source_id = s.id AND a.read = 0) AS unread_count \
    FROM sources s";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Source> {
    Ok(Source {
        id: row.get(0)?,
        title: row.get(1)?,
        feed_url: row.get(2)?,
        site_url: row.get(3)?,
        added_at: row.get(4)?,
        provider: FeedProvider::from_db(&row.get::<_, String>(5)?),
        unread_count: row.get(6)?,
    })
}

pub fn insert(conn: &Connection, discovered: &Discovered, now: i64) -> AppResult<Source> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM sources WHERE feed_url = ?1",
            [discovered.feed_url.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    if existing.is_some() {
        return Err(AppError::DuplicateSource);
    }

    let title = discovered
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| host_label(&discovered.feed_url));

    conn.execute(
        "INSERT INTO sources (title, feed_url, site_url, added_at, provider, position) \
         VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(MAX(position) + 1, 0) FROM sources))",
        params![
            title,
            discovered.feed_url.as_str(),
            discovered.site_url.as_deref(),
            now,
            discovered.provider.as_str()
        ],
    )?;

    get(conn, conn.last_insert_rowid())?
        .ok_or_else(|| AppError::db("source missing right after insert"))
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Option<Source>> {
    Ok(conn
        .query_row(&format!("{SELECT} WHERE s.id = ?1"), [id], from_row)
        .optional()?)
}

pub fn list(conn: &Connection) -> AppResult<Vec<Source>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} ORDER BY s.position, s.title COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn rename(conn: &Connection, id: i64, title: &str) -> AppResult<Source> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::InvalidInput("A source needs a name.".to_string()));
    }

    let changed = conn.execute(
        "UPDATE sources SET title = ?1 WHERE id = ?2",
        params![title, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("That source no longer exists.".to_string()));
    }

    get(conn, id)?.ok_or_else(|| AppError::NotFound("That source no longer exists.".to_string()))
}

pub fn reorder(conn: &mut Connection, ids: &[i64]) -> AppResult<()> {
    let tx = conn.transaction()?;
    for (index, id) in ids.iter().enumerate() {
        tx.execute(
            "UPDATE sources SET position = ?2 WHERE id = ?1",
            params![id, index as i64],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn remove(conn: &Connection, id: i64) -> AppResult<()> {
    let changed = conn.execute("DELETE FROM sources WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound("That source no longer exists.".to_string()));
    }
    Ok(())
}

fn host_label(feed_url: &str) -> String {
    reqwest::Url::parse(feed_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_else(|| feed_url.to_string())
}
