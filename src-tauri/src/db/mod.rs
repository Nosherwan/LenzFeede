pub mod articles;
pub mod migrations;
pub mod sources;

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::error::{AppError, AppResult};

/// Shared SQLite handle. A single connection behind a mutex is plenty for a
/// local reader and keeps write ordering trivial.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

impl Db {
    pub fn open(path: &Path) -> AppResult<Self> {
        let mut conn = Connection::open(path).map_err(AppError::db)?;
        Self::prepare(&mut conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        Self::prepare(&mut conn).expect("migrate in-memory database");
        Self {
            conn: Arc::new(Mutex::new(conn)),
        }
    }

    fn prepare(conn: &mut Connection) -> AppResult<()> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrations::migrate(conn)
    }

    /// Remove every source/article and compact the file. `secure_delete`
    /// overwrites freed pages before `VACUUM` rebuilds the database.
    pub fn clear(&self) -> AppResult<()> {
        self.with(|conn| {
            conn.execute_batch(
                "PRAGMA secure_delete = ON;
                 DELETE FROM articles;
                 DELETE FROM sources;
                 DELETE FROM sqlite_sequence;
                 VACUUM;",
            )?;
            Ok(())
        })
    }

    pub fn with<T>(&self, f: impl FnOnce(&mut Connection) -> AppResult<T>) -> AppResult<T> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| AppError::db("database lock poisoned"))?;
        f(&mut guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeds::parse::ParsedEntry;

    fn entry(guid: &str) -> ParsedEntry {
        ParsedEntry {
            external_id: guid.to_string(),
            title: format!("Post {guid}"),
            link: format!("https://example.com/{guid}"),
            summary: "Short".to_string(),
            content: "<p>Hello</p>".to_string(),
            image_url: None,
            published_at: Some(1_700_000_000_000),
        }
    }

    #[test]
    fn migrations_are_idempotent() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrations::migrate(&mut conn).unwrap();
        migrations::migrate(&mut conn).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 3);
    }

    #[test]
    fn refetch_deduplicates_and_preserves_flags() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: Some("Example".to_string()),
                site_url: None,
                entries: vec![entry("a"), entry("b")],
            },
        };
        let source = crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        db.with(|conn| articles::mark_read(conn, 1)).unwrap();
        db.with(|conn| articles::set_starred(conn, 2, true)).unwrap();

        db.with(|conn| articles::upsert_many(conn, source.id, &[entry("a"), entry("b")], 2))
            .unwrap();

        db.with(|conn| {
            let all = articles::list(
                conn,
                &crate::models::ArticleQuery {
                    source_id: None,
                    filter: None,
                },
            )?;
            assert_eq!(all.len(), 2);
            let a = all.iter().find(|article| article.title == "Post a").unwrap();
            let b = all.iter().find(|article| article.title == "Post b").unwrap();
            assert_eq!(a.id, 1);
            assert!(a.read);
            assert!(b.starred);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn unread_count_tracks_read_state_and_delete_cascades() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a"), entry("b"), entry("c")],
            },
        };
        let source = crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();
        assert_eq!(source.unread_count, 3);

        db.with(|conn| articles::mark_read(conn, 1)).unwrap();
        let sources = db.with(|conn| sources::list(conn)).unwrap();
        assert_eq!(sources[0].unread_count, 2);

        db.with(|conn| sources::remove(conn, source.id)).unwrap();
        let remaining = db
            .with(|conn| {
                Ok(conn.query_row("SELECT COUNT(*) FROM articles", [], |row| {
                    row.get::<_, i64>(0)
                })?)
            })
            .unwrap();
        assert_eq!(remaining, 0);
    }
    #[test]
    fn marks_every_article_in_every_source_read() {
        let db = Db::in_memory();
        for (index, feed_url) in ["https://example.com/a", "https://example.com/b"]
            .iter()
            .enumerate()
        {
            let discovered = crate::feeds::discover::Discovered {
                feed_url: feed_url.to_string(),
                title: Some(format!("Source {index}")),
                site_url: None,
                provider: crate::models::FeedProvider::Direct,
                feed: crate::feeds::parse::ParsedFeed {
                    title: None,
                    site_url: None,
                    entries: vec![entry("one"), entry("two")],
                },
            };
            crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();
        }

        let changed = db.with(|conn| articles::mark_all_read(conn)).unwrap();
        let sources = db.with(|conn| sources::list(conn)).unwrap();

        assert_eq!(changed, 4);
        assert!(sources.iter().all(|source| source.unread_count == 0));
    }

    #[test]
    fn marks_every_article_in_a_source_read() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a"), entry("b")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        let cleared = db
            .with(|conn| articles::mark_source_read(conn, 1))
            .unwrap();
        let sources = db.with(|conn| sources::list(conn)).unwrap();

        assert_eq!(cleared, 2);
        assert_eq!(sources[0].unread_count, 0);
    }

    #[test]
    fn reorders_sources_and_appends_new_ones() {
        let db = Db::in_memory();
        let mut ids = Vec::new();

        for name in ["Alpha", "Bravo", "Charlie"] {
            let discovered = crate::feeds::discover::Discovered {
                feed_url: format!("https://example.com/{name}"),
                title: Some(name.to_string()),
                site_url: None,
                provider: crate::models::FeedProvider::Direct,
                feed: crate::feeds::parse::ParsedFeed {
                    title: None,
                    site_url: None,
                    entries: vec![entry("one")],
                },
            };
            ids.push(crate::feeds::fetch::store_source(&db, discovered, 1).unwrap().id);
        }

        db.with(|conn| sources::reorder(conn, &[ids[2], ids[0], ids[1]]))
            .unwrap();
        let titles: Vec<String> = db
            .with(|conn| sources::list(conn))
            .unwrap()
            .into_iter()
            .map(|source| source.title)
            .collect();
        assert_eq!(titles, vec!["Charlie", "Alpha", "Bravo"]);

        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/Delta".to_string(),
            title: Some("Delta".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("two")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        let titles: Vec<String> = db
            .with(|conn| sources::list(conn))
            .unwrap()
            .into_iter()
            .map(|source| source.title)
            .collect();
        assert_eq!(titles.last().map(String::as_str), Some("Delta"));
    }

    #[test]
    fn filters_read_articles() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a"), entry("b")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();
        db.with(|conn| articles::set_read(conn, 1, true)).unwrap();

        let read = db
            .with(|conn| {
                articles::list(
                    conn,
                    &crate::models::ArticleQuery {
                        source_id: None,
                        filter: Some(crate::models::ArticleFilter::Read),
                    },
                )
            })
            .unwrap();
        let unread = db
            .with(|conn| {
                articles::list(
                    conn,
                    &crate::models::ArticleQuery {
                        source_id: None,
                        filter: Some(crate::models::ArticleFilter::Unread),
                    },
                )
            })
            .unwrap();

        assert_eq!(read.len(), 1);
        assert_eq!(read[0].id, 1);
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].id, 2);
    }

    #[test]
    fn toggles_individual_read_state() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        db.with(|conn| articles::set_read(conn, 1, true)).unwrap();
        assert_eq!(db.with(|conn| sources::list(conn)).unwrap()[0].unread_count, 0);

        db.with(|conn| articles::set_read(conn, 1, false)).unwrap();
        assert_eq!(db.with(|conn| sources::list(conn)).unwrap()[0].unread_count, 1);
    }

    #[test]
    fn clear_removes_sources_and_articles() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a"), entry("b")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        db.clear().unwrap();

        let counts = db
            .with(|conn| {
                Ok((
                    conn.query_row("SELECT COUNT(*) FROM sources", [], |row| row.get::<_, i64>(0))?,
                    conn.query_row("SELECT COUNT(*) FROM articles", [], |row| row.get::<_, i64>(0))?,
                ))
            })
            .unwrap();
        assert_eq!(counts, (0, 0));

        let sequences: i64 = db
            .with(|conn| Ok(conn.query_row("SELECT COUNT(*) FROM sqlite_sequence", [], |row| row.get(0))?))
            .unwrap();
        assert_eq!(sequences, 0);
    }

    #[test]
    fn persists_og_images_without_overwriting() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://example.com/feed".to_string(),
            title: Some("Example".to_string()),
            site_url: None,
            provider: crate::models::FeedProvider::Direct,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("a")],
            },
        };
        crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();

        db.with(|conn| articles::set_image_if_missing(conn, 1, "https://img.example/a.jpg"))
            .unwrap();
        db.with(|conn| articles::set_image_if_missing(conn, 1, "https://img.example/b.jpg"))
            .unwrap();

        let article = db.with(|conn| articles::get(conn, 1)).unwrap().unwrap();
        assert_eq!(article.image_url.as_deref(), Some("https://img.example/a.jpg"));
    }

    #[test]
    fn stores_provider_and_surfaces_it_on_articles() {
        let db = Db::in_memory();
        let discovered = crate::feeds::discover::Discovered {
            feed_url: "https://news.google.com/rss/search?q=site%3Aexample.com".to_string(),
            title: Some("example.com".to_string()),
            site_url: Some("https://example.com".to_string()),
            provider: crate::models::FeedProvider::Google,
            feed: crate::feeds::parse::ParsedFeed {
                title: None,
                site_url: None,
                entries: vec![entry("g1")],
            },
        };

        let source = crate::feeds::fetch::store_source(&db, discovered, 1).unwrap();
        assert_eq!(source.provider, crate::models::FeedProvider::Google);

        let articles = db
            .with(|conn| articles::list(conn, &crate::models::ArticleQuery::default()))
            .unwrap();

        assert_eq!(articles.len(), 1);
        assert_eq!(
            articles[0].source_provider,
            crate::models::FeedProvider::Google
        );
    }
}
