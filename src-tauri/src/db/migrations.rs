use rusqlite::Connection;

use crate::error::AppResult;

/// Append-only list of schema migrations. Index + 1 is the `user_version`
/// reached after applying the migration at that index.
const MIGRATIONS: &[&str] = &[V1_INITIAL, V2_SOURCE_PROVIDER, V3_SOURCE_POSITION];

const V1_INITIAL: &str = r#"
CREATE TABLE sources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    feed_url TEXT NOT NULL UNIQUE,
    site_url TEXT,
    added_at INTEGER NOT NULL
);

CREATE TABLE articles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    external_id TEXT NOT NULL,
    title TEXT NOT NULL,
    link TEXT NOT NULL,
    summary TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL DEFAULT '',
    image_url TEXT,
    published_at INTEGER,
    read INTEGER NOT NULL DEFAULT 0,
    starred INTEGER NOT NULL DEFAULT 0,
    fetched_at INTEGER NOT NULL,
    UNIQUE (source_id, external_id)
);

CREATE INDEX idx_articles_order ON articles (published_at DESC, id DESC);
CREATE INDEX idx_articles_source ON articles (source_id, published_at DESC);
"#;

const V2_SOURCE_PROVIDER: &str = r#"
ALTER TABLE sources ADD COLUMN provider TEXT NOT NULL DEFAULT 'direct';
"#;

const V3_SOURCE_POSITION: &str = r#"
ALTER TABLE sources ADD COLUMN position INTEGER NOT NULL DEFAULT 0;
UPDATE sources SET position = id;
"#;

pub fn migrate(conn: &mut Connection) -> AppResult<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_a_v1_database_without_losing_sources() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(V1_INITIAL).unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        conn.execute(
            "INSERT INTO sources (title, feed_url, added_at) VALUES ('Old', 'https://old.example/feed', 1)",
            [],
        )
        .unwrap();

        migrate(&mut conn).unwrap();

        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        let provider: String = conn
            .query_row("SELECT provider FROM sources", [], |row| row.get(0))
            .unwrap();

        let position: i64 = conn
            .query_row("SELECT position FROM sources", [], |row| row.get(0))
            .unwrap();

        assert_eq!(version, 3);
        assert_eq!(provider, "direct");
        assert_eq!(position, 1);
    }
}
