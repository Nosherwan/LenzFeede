use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::db::Db;
use crate::error::{AppError, AppResult};

const FORMAT: &str = "lenzfeede-backup";
const VERSION: u32 = 1;
const MAX_BACKUP_BYTES: u64 = 100 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub format: String,
    pub version: u32,
    pub exported_at: i64,
    pub sources: Vec<BackupSource>,
    pub articles: Vec<BackupArticle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSource {
    pub title: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub provider: String,
    pub position: i64,
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupArticle {
    pub source_feed_url: String,
    pub external_id: String,
    pub title: String,
    pub link: String,
    pub summary: String,
    pub content: String,
    pub image_url: Option<String>,
    pub published_at: Option<i64>,
    pub read: bool,
    pub starred: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSummary {
    pub sources: usize,
    pub articles: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub sources_added: usize,
    pub sources_existing: usize,
    pub articles_added: usize,
    pub articles_existing: usize,
}

pub fn export_to_path(db: &Db, path: &Path, now: i64) -> AppResult<ExportSummary> {
    let backup = db.with(|conn| {
        let mut source_stmt = conn.prepare(
            "SELECT title, feed_url, site_url, provider, position, added_at \
             FROM sources ORDER BY position, id",
        )?;
        let sources = source_stmt
            .query_map([], |row| {
                Ok(BackupSource {
                    title: row.get(0)?,
                    feed_url: row.get(1)?,
                    site_url: row.get(2)?,
                    provider: row.get(3)?,
                    position: row.get(4)?,
                    added_at: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut article_stmt = conn.prepare(
            "SELECT s.feed_url, a.external_id, a.title, a.link, a.summary, a.content, \
             a.image_url, a.published_at, a.read, a.starred \
             FROM articles a JOIN sources s ON s.id = a.source_id \
             ORDER BY s.position, a.published_at DESC, a.id DESC",
        )?;
        let articles = article_stmt
            .query_map([], |row| {
                Ok(BackupArticle {
                    source_feed_url: row.get(0)?,
                    external_id: row.get(1)?,
                    title: row.get(2)?,
                    link: row.get(3)?,
                    summary: row.get(4)?,
                    content: row.get(5)?,
                    image_url: row.get(6)?,
                    published_at: row.get(7)?,
                    read: row.get::<_, i64>(8)? != 0,
                    starred: row.get::<_, i64>(9)? != 0,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(Backup {
            format: FORMAT.to_string(),
            version: VERSION,
            exported_at: now,
            sources,
            articles,
        })
    })?;

    let json = serde_json::to_string_pretty(&backup)
        .map_err(|error| AppError::InvalidInput(format!("Couldn’t build the backup file: {error}")))?;
    fs::write(path, json).map_err(|error| {
        AppError::InvalidInput(format!(
            "Couldn’t save the backup to that location. Choose another folder and try again ({error})."
        ))
    })?;

    Ok(ExportSummary {
        sources: backup.sources.len(),
        articles: backup.articles.len(),
    })
}

pub fn import_from_path(db: &Db, path: &Path, now: i64) -> AppResult<ImportSummary> {
    let metadata = fs::metadata(path).map_err(|error| {
        AppError::InvalidInput(format!("Couldn’t open that backup file ({error})."))
    })?;
    if metadata.len() > MAX_BACKUP_BYTES {
        return Err(AppError::InvalidInput(
            "That backup is too large to import (over 100 MB).".to_string(),
        ));
    }

    let contents = fs::read_to_string(path).map_err(|error| {
        AppError::InvalidInput(format!("Couldn’t read that backup file ({error})."))
    })?;
    let backup: Backup = serde_json::from_str(&contents).map_err(|_| {
        AppError::InvalidInput("That file isn’t a valid LenzFeede backup.".to_string())
    })?;

    if backup.format != FORMAT {
        return Err(AppError::InvalidInput(
            "That file isn’t a LenzFeede backup.".to_string(),
        ));
    }
    if backup.version != VERSION {
        return Err(AppError::InvalidInput(
            "That backup was made by a different LenzFeede version and can’t be imported."
                .to_string(),
        ));
    }

    db.with(|conn| import_backup(conn, &backup, now))
}

fn import_backup(
    conn: &mut rusqlite::Connection,
    backup: &Backup,
    now: i64,
) -> AppResult<ImportSummary> {
    let tx = conn.transaction()?;
    let mut summary = ImportSummary {
        sources_added: 0,
        sources_existing: 0,
        articles_added: 0,
        articles_existing: 0,
    };
    let mut source_ids: HashMap<&str, i64> = HashMap::new();
    let mut next_position: i64 = tx.query_row(
        "SELECT COALESCE(MAX(position), -1) + 1 FROM sources",
        [],
        |row| row.get(0),
    )?;

    let mut sources: Vec<&BackupSource> = backup.sources.iter().collect();
    sources.sort_by_key(|source| source.position);

    for source in sources {
        if source.feed_url.trim().is_empty() || source_ids.contains_key(source.feed_url.as_str()) {
            continue;
        }

        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM sources WHERE feed_url = ?1",
                [source.feed_url.as_str()],
                |row| row.get(0),
            )
            .optional()?;

        let id = if let Some(id) = existing {
            summary.sources_existing += 1;
            id
        } else {
            tx.execute(
                "INSERT INTO sources (title, feed_url, site_url, added_at, provider, position) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    source.title,
                    source.feed_url,
                    source.site_url,
                    source.added_at,
                    source.provider,
                    next_position,
                ],
            )?;
            next_position += 1;
            summary.sources_added += 1;
            tx.last_insert_rowid()
        };
        source_ids.insert(source.feed_url.as_str(), id);
    }

    let mut insert = tx.prepare(
        "INSERT INTO articles \
         (source_id, external_id, title, link, summary, content, image_url, published_at, read, starred, fetched_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11) \
         ON CONFLICT (source_id, external_id) DO NOTHING",
    )?;

    for article in &backup.articles {
        let Some(source_id) = source_ids.get(article.source_feed_url.as_str()) else {
            return Err(AppError::InvalidInput(
                "That backup is incomplete: an article refers to a missing source.".to_string(),
            ));
        };
        let external_id = if article.external_id.trim().is_empty() {
            article.link.as_str()
        } else {
            article.external_id.as_str()
        };
        let inserted = insert.execute(params![
            source_id,
            external_id,
            article.title,
            article.link,
            article.summary,
            article.content,
            article.image_url,
            article.published_at,
            if article.read { 1 } else { 0 },
            if article.starred { 1 } else { 0 },
            now,
        ])?;
        if inserted > 0 {
            summary.articles_added += 1;
        } else {
            summary.articles_existing += 1;
        }
    }

    drop(insert);
    tx.commit()?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_db() -> Db {
        let db = Db::in_memory();
        db.with(|conn| {
            conn.execute(
                "INSERT INTO sources (title, feed_url, site_url, added_at, provider, position) \
                 VALUES ('Example', 'https://example.com/feed', 'https://example.com', 10, 'direct', 0)",
                [],
            )?;
            conn.execute(
                "INSERT INTO articles \
                 (source_id, external_id, title, link, summary, content, image_url, published_at, read, starred, fetched_at) \
                 VALUES (1, 'guid-1', 'First post', 'https://example.com/1', 'Short', '<p>Hello</p>', NULL, 100, 1, 1, 10)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
        db
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("lenzfeede-{name}-{}.json", std::process::id()))
    }

    #[test]
    fn round_trips_sources_articles_and_reading_state() {
        let db = fixture_db();
        let path = temp_path("roundtrip");
        let exported = export_to_path(&db, &path, 50).unwrap();
        assert_eq!(exported.sources, 1);
        assert_eq!(exported.articles, 1);

        db.clear().unwrap();
        let imported = import_from_path(&db, &path, 60).unwrap();
        assert_eq!(imported.sources_added, 1);
        assert_eq!(imported.articles_added, 1);

        db.with(|conn| {
            let source = conn
                .query_row(
                    "SELECT title, site_url, provider, position FROM sources",
                    [],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(3)?)),
                )?;
            assert_eq!(source, ("Example".to_string(), "https://example.com".to_string(), "direct".to_string(), 0));

            let article = conn.query_row(
                "SELECT title, content, read, starred, external_id FROM articles",
                [],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?, row.get::<_, i64>(3)?, row.get::<_, String>(4)?)),
            )?;
            assert_eq!(article, ("First post".to_string(), "<p>Hello</p>".to_string(), 1, 1, "guid-1".to_string()));
            Ok(())
        })
        .unwrap();

        let _ = fs::remove_file(path);
    }

    #[test]
    fn importing_twice_keeps_existing_items() {
        let db = fixture_db();
        let path = temp_path("merge");
        export_to_path(&db, &path, 50).unwrap();

        let second = import_from_path(&db, &path, 60).unwrap();
        assert_eq!(second.sources_added, 0);
        assert_eq!(second.sources_existing, 1);
        assert_eq!(second.articles_added, 0);
        assert_eq!(second.articles_existing, 1);
        assert_eq!(db.with(|conn| Ok(crate::db::sources::list(conn)?.len())).unwrap(), 1);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_non_backup_files_and_missing_sources() {
        let db = Db::in_memory();
        let bad_path = temp_path("bad");
        fs::write(&bad_path, "{\"format\":\"other\",\"version\":1,\"exportedAt\":0,\"sources\":[],\"articles\":[]}").unwrap();
        let error = import_from_path(&db, &bad_path, 1).unwrap_err();
        assert!(error.message().contains("isn’t a LenzFeede backup"));

        fs::write(&bad_path, "not json").unwrap();
        let error = import_from_path(&db, &bad_path, 1).unwrap_err();
        assert!(error.message().contains("valid LenzFeede backup"));

        let incomplete = temp_path("incomplete");
        fs::write(
            &incomplete,
            "{\"format\":\"lenzfeede-backup\",\"version\":1,\"exportedAt\":0,\"sources\":[],\"articles\":[{\"sourceFeedUrl\":\"https://missing.example/feed\",\"externalId\":\"a\",\"title\":\"A\",\"link\":\"https://missing.example/a\",\"summary\":\"\",\"content\":\"\",\"imageUrl\":null,\"publishedAt\":null,\"read\":false,\"starred\":false}]}",
        )
        .unwrap();
        let error = import_from_path(&db, &incomplete, 1).unwrap_err();
        assert!(error.message().contains("missing source"));

        let _ = fs::remove_file(bad_path);
        let _ = fs::remove_file(incomplete);
    }
}
