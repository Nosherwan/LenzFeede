use super::discover::{discover, Discovered};
use super::http::HttpClient;
use super::parse::{article_image, ParsedEntry};
use crate::error::AppResult;
use crate::models::{Preview, PreviewArticle};

const PREVIEW_LIMIT: usize = 3;

/// Resolve a URL to a feed and describe it without touching the database.
pub async fn preview<H: HttpClient + ?Sized>(http: &H, input: &str) -> AppResult<Preview> {
    let discovered = discover(http, input).await?;
    Ok(build_preview(http, discovered).await)
}

async fn build_preview<H: HttpClient + ?Sized>(http: &H, discovered: Discovered) -> Preview {
    let Discovered {
        feed_url,
        title,
        site_url,
        provider,
        feed,
    } = discovered;

    let mut entries = feed.entries;
    entries.sort_by(|left, right| right.published_at.cmp(&left.published_at));
    entries.truncate(PREVIEW_LIMIT);

    let (first, second, third) = tokio::join!(
        preview_image(http, entries.first()),
        preview_image(http, entries.get(1)),
        preview_image(http, entries.get(2)),
    );
    for (entry, image) in entries.iter_mut().zip([first, second, third]) {
        if let Some(image) = image {
            entry.image_url = Some(image);
        }
    }

    let title = title
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| host_label(&feed_url));

    let articles = entries
        .into_iter()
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

/// Fill preview images from the article page when the feed has none.
async fn preview_image<H: HttpClient + ?Sized>(
    http: &H,
    entry: Option<&ParsedEntry>,
) -> Option<String> {
    let entry = entry?;
    if entry.image_url.is_some() {
        return None;
    }

    let response = http.get(&entry.link).await.ok()?;
    if !(200..=299).contains(&response.status) {
        return None;
    }
    article_image(&response.body, &response.final_url)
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
    const PLAIN: &str = include_str!("../../tests/fixtures/plain.xml");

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
    async fn preview_fills_images_from_article_pages() {
        let client = FakeClient::new()
            .feed("https://example.com/feed.xml", PLAIN)
            .html(
                "https://example.com/a",
                r#"<meta property="og:image" content="/images/a.jpg">"#,
            )
            .html(
                "https://example.com/b",
                r#"<meta property="og:image" content="https://cdn.example.com/b.jpg">"#,
            );

        let preview = preview(&client, "https://example.com/feed.xml")
            .await
            .unwrap();

        assert_eq!(
            preview.articles[0].image_url.as_deref(),
            Some("https://example.com/images/a.jpg")
        );
        assert_eq!(
            preview.articles[1].image_url.as_deref(),
            Some("https://cdn.example.com/b.jpg")
        );
    }

    #[tokio::test]
    async fn preview_failure_reports_reason() {
        let client = FakeClient::new().html("https://example.com/", "<html></html>");

        let error = preview(&client, "https://example.com/").await.unwrap_err();
        assert_eq!(error.kind(), "noFeed");
    }
}
