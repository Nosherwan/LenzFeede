use serde::{Deserialize, Serialize};

/// Where a source's articles actually come from. `Direct` is the site's own
/// feed; `Google`/`Bing` mean the site blocked us and a search feed is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FeedProvider {
    #[default]
    Direct,
    Google,
    Bing,
}

impl FeedProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            FeedProvider::Direct => "direct",
            FeedProvider::Google => "google",
            FeedProvider::Bing => "bing",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "google" => FeedProvider::Google,
            "bing" => FeedProvider::Bing,
            _ => FeedProvider::Direct,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopularFeed {
    pub rank: u32,
    pub title: String,
    pub host: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: i64,
    pub title: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub added_at: i64,
    pub provider: FeedProvider,
    pub unread_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: i64,
    pub source_id: i64,
    pub source_title: String,
    pub source_provider: FeedProvider,
    pub title: String,
    pub link: String,
    pub summary: String,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub published_at: Option<i64>,
    pub read: bool,
    pub starred: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub title: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub provider: FeedProvider,
    pub articles: Vec<PreviewArticle>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewArticle {
    pub title: String,
    pub image_url: Option<String>,
    pub published_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleQuery {
    pub source_id: Option<i64>,
    pub filter: Option<ArticleFilter>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArticleFilter {
    #[default]
    All,
    Unread,
    Starred,
    Read,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceError {
    pub source_id: i64,
    pub source_title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshReport {
    pub updated: i64,
    pub errors: Vec<SourceError>,
}
