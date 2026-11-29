use tokio::task::JoinSet;

use super::discover::Discovered;
use super::http::HttpClient;
use super::parse::{parse_feed, ParsedEntry};
use crate::db::{articles, sources, Db};
use crate::error::{AppError, AppResult};
use crate::models::{RefreshReport, Source, SourceError};

pub struct FetchedSource {
    pub source_id: i64,
    pub source_title: String,
    pub result: AppResult<Vec<ParsedEntry>>,
}

pub async fn fetch_entries<H: HttpClient + ?Sized>(
    http: &H,
    feed_url: &str,
) -> AppResult<Vec<ParsedEntry>> {
    let response = http.get(feed_url).await?;
    if !(200..=299).contains(&response.status) {
        return Err(AppError::Http(response.status));
    }
    let feed = parse_feed(response.body.as_bytes(), &response.final_url)?;
    Ok(feed.entries)
}

/// Persist a freshly discovered feed and its entries in one transaction.
pub fn store_source(db: &Db, discovered: Discovered, now: i64) -> AppResult<Source> {
    db.with(|conn| {
        let tx = conn.transaction()?;
        let source = sources::insert(&tx, &discovered, now)?;
        articles::upsert_many(&tx, source.id, &discovered.feed.entries, now)?;
        let source = sources::get(&tx, source.id)?
            .ok_or_else(|| AppError::db("source missing after storing entries"))?;
        tx.commit()?;
        Ok(source)
    })
}

/// Fetch every source concurrently. A failure is captured per source so one
/// dead feed never blocks the rest.
pub async fn refresh_all<H>(http: &H, source_list: &[Source]) -> Vec<FetchedSource>
where
    H: HttpClient + Clone + 'static,
{
    let mut set = JoinSet::new();

    for source in source_list {
        let http = http.clone();
        let feed_url = source.feed_url.clone();
        let source_id = source.id;
        let source_title = source.title.clone();

        set.spawn(async move {
            let result = fetch_entries(&http, &feed_url).await;
            FetchedSource {
                source_id,
                source_title,
                result,
            }
        });
    }

    let mut fetched = Vec::new();
    while let Some(joined) = set.join_next().await {
        if let Ok(item) = joined {
            fetched.push(item);
        }
    }

    fetched.sort_by(|left, right| left.source_title.cmp(&right.source_title));
    fetched
}

pub fn apply(db: &Db, fetched: Vec<FetchedSource>, now: i64) -> AppResult<RefreshReport> {
    let mut updated = 0;
    let mut errors = Vec::new();

    for item in fetched {
        match item.result {
            Ok(entries) => {
                let count =
                    db.with(|conn| articles::upsert_many(conn, item.source_id, &entries, now))?;
                updated += count as i64;
            }
            Err(error) => errors.push(SourceError {
                source_id: item.source_id,
                source_title: item.source_title,
                message: error.message(),
            }),
        }
    }

    Ok(RefreshReport { updated, errors })
}
