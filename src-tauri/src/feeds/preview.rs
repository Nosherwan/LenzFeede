use super::discover::{discover, Discovered};
use super::http::HttpClient;
use crate::error::AppResult;
use crate::models::{Preview, PreviewArticle};

const PREVIEW_LIMIT: usize = 3;

/// Resolve a URL to a feed and describe it without touching the database.
pub async fn preview<H: HttpClient + ?Sized>(http: &H, input: &str) -> AppResult<Preview> {
    let discovered = discover(http, input).await?;
    Ok(build_preview(discovered))
}

fn build_preview(discovered: Discovered) -> Preview {
    let Discovered {
        feed_url,
        title,
        site_url,
        provider,
        feed,
    } = discovered;

    let mut entries = feed.entries;
    entries.sort_by(|left, right| right.published_at.cmp(&left.published_at));

    let title = title
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| host_label(&feed_url));

    let articles = entries
        .into_iter()
        .take(PREVIEW_LIMIT)
        .map(|entry| PreviewArticle {
            title: entry.title,
            image_url: entry.image_url,
            published_at: entry.published_at,
        })
        .collect();

    Preview {
        title,
        feed_url,
        site_url,
        provider,
        articles,
    }
}

fn host_label(feed_url: &str) -> String {
    reqwest::Url::parse(feed_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_else(|| feed_url.to_string())
}

#[cfg(test)]
mod tests {
    use crate::feeds::http::testing::FakeClient;

    use super::*;

    const RSS: &str = include_str!("../../tests/fixtures/rss.xml");

    #[tokio::test]
    async fn previews_latest_three_articles() {
        let client = FakeClient::new().feed("https://example.com/feed.xml", RSS);

        let preview = preview(&client, "https://example.com/feed.xml")
            .await
            .unwrap();

        assert_eq!(preview.title, "Example Blog");
        assert_eq!(preview.feed_url, "https://example.com/feed.xml");
        assert_eq!(preview.provider, crate::models::FeedProvider::Direct);
        assert_eq!(preview.articles.len(), 3);
        assert_eq!(preview.articles[0].title, "Fourth");
        assert_eq!(
            preview.articles[0].image_url.as_deref(),
            Some("https://example.com/images/four.jpg")
        );
    }

    #[tokio::test]
    async fn preview_failure_reports_reason() {
        let client = FakeClient::new().html("https://example.com/", "<html></html>");

        let error = preview(&client, "https://example.com/").await.unwrap_err();
        assert_eq!(error.kind(), "noFeed");
    }
}
