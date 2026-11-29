use std::collections::HashSet;
use std::time::Duration;

use reqwest::Url;
use scraper::{Html, Selector};

use super::http::HttpClient;
use super::parse::{parse_feed, ParsedFeed};
use crate::error::{AppError, AppResult};
use crate::models::FeedProvider;

const COMMON_PATHS: [&str; 5] = ["/feed", "/rss", "/atom.xml", "/feed.xml", "/rss.xml"];
/// Origin probes run in parallel; a dead host must not stall the fallback chain.
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug)]
pub struct Discovered {
    pub feed_url: String,
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub provider: FeedProvider,
    pub feed: ParsedFeed,
}

/// Resolve a web address to a feed: use the response itself when it is a feed,
/// otherwise look for `<link rel="alternate">` and finally probe common paths.
pub async fn discover<H: HttpClient + ?Sized>(http: &H, input: &str) -> AppResult<Discovered> {
    let start = normalize_url(input)?;

    match discover_direct(http, &start).await {
        Ok(discovered) => Ok(discovered),
        Err(error) => {
            // FeedBurner's old feedproxy.google.com aliases now 404; the same
            // path is still served from feeds.feedburner.com.
            if let Some(alias) = feedburner_alias(&start) {
                if let Ok(discovered) = discover_direct(http, &alias).await {
                    return Ok(discovered);
                }
            }

            // `NoFeed` means the page was fetched and its own common paths were
            // already probed. Any other failure (unreachable, timeout, HTTP
            // error) skipped them, so probe the origin root in parallel.
            if !matches!(error, AppError::NoFeed) {
                if let Some(discovered) = probe_origin_paths(http, &start).await {
                    return Ok(discovered);
                }
            }

            match super::indirect::search(http, &start).await {
                Some(discovered) => Ok(discovered),
                None => Err(error),
            }
        }
    }
}

async fn discover_direct<H: HttpClient + ?Sized>(http: &H, start: &Url) -> AppResult<Discovered> {
    let page = http.get(start.as_str()).await?;
    if !(200..=299).contains(&page.status) {
        return Err(AppError::Http(page.status));
    }

    if let Ok(feed) = parse_feed(page.body.as_bytes(), &page.final_url) {
        return Ok(feed_from(page.final_url, feed));
    }

    let mut candidates = feed_links(&page.body, &page.final_url);
    candidates.extend(common_path_candidates(&page.final_url));

    let mut seen = HashSet::new();
    for candidate in candidates {
        if candidate == page.final_url || !seen.insert(candidate.clone()) {
            continue;
        }
        if let Some(discovered) = try_candidate(http, &candidate).await {
            return Ok(discovered);
        }
    }

    Err(AppError::NoFeed)
}

async fn probe_origin_paths<H: HttpClient + ?Sized>(
    http: &H,
    start: &Url,
) -> Option<Discovered> {
    let candidates = common_path_candidates(start.as_str());
    if candidates.len() < COMMON_PATHS.len() {
        return None;
    }

    let (first, second, third, fourth, fifth) = tokio::join!(
        try_candidate_probe(http, &candidates[0]),
        try_candidate_probe(http, &candidates[1]),
        try_candidate_probe(http, &candidates[2]),
        try_candidate_probe(http, &candidates[3]),
        try_candidate_probe(http, &candidates[4]),
    );

    [first, second, third, fourth, fifth]
        .into_iter()
        .flatten()
        .next()
}

async fn try_candidate_probe<H: HttpClient + ?Sized>(
    http: &H,
    url: &str,
) -> Option<Discovered> {
    let response = tokio::time::timeout(PROBE_TIMEOUT, http.get(url))
        .await
        .ok()?
        .ok()?;
    if !(200..=299).contains(&response.status) {
        return None;
    }
    let feed = parse_feed(response.body.as_bytes(), &response.final_url).ok()?;
    Some(feed_from(response.final_url, feed))
}

async fn try_candidate<H: HttpClient + ?Sized>(http: &H, url: &str) -> Option<Discovered> {
    let response = http.get(url).await.ok()?;
    if !(200..=299).contains(&response.status) {
        return None;
    }
    let feed = parse_feed(response.body.as_bytes(), &response.final_url).ok()?;
    Some(feed_from(response.final_url, feed))
}

fn feed_from(feed_url: String, feed: ParsedFeed) -> Discovered {
    Discovered {
        title: feed.title.clone(),
        site_url: feed.site_url.clone(),
        feed_url,
        provider: FeedProvider::Direct,
        feed,
    }
}

fn feedburner_alias(site: &Url) -> Option<Url> {
    if site.host_str()? != "feedproxy.google.com" {
        return None;
    }

    let mut alias = Url::parse("https://feeds.feedburner.com").ok()?;
    alias.set_path(site.path());
    alias.set_query(site.query());
    Some(alias)
}

pub fn normalize_url(input: &str) -> AppResult<Url> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AppError::InvalidUrl("the address is empty".to_string()));
    }

    let with_scheme = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };

    let url = Url::parse(&with_scheme).map_err(|error| AppError::InvalidUrl(error.to_string()))?;
    match url.scheme() {
        "http" | "https" => {}
        _ => {
            return Err(AppError::InvalidUrl(
                "only http and https addresses are supported".to_string(),
            ));
        }
    }
    if url.host_str().is_none() {
        return Err(AppError::InvalidUrl(
            "the address has no host name".to_string(),
        ));
    }

    Ok(url)
}

fn feed_links(html: &str, base_url: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    let Ok(selector) = Selector::parse("link[href]") else {
        return Vec::new();
    };
    let base = Url::parse(base_url).ok();

    let mut links = Vec::new();
    for element in document.select(&selector) {
        let value = element.value();
        let rel = value.attr("rel").unwrap_or("").to_ascii_lowercase();
        if !rel.split_whitespace().any(|part| part == "alternate") {
            continue;
        }
        let kind = value.attr("type").unwrap_or("").to_ascii_lowercase();
        if !is_feed_type(&kind) {
            continue;
        }
        let href = value.attr("href").unwrap_or("").trim();
        if href.is_empty() || href.starts_with("data:") {
            continue;
        }
        links.push(absolutize(base.as_ref(), href));
    }

    links
}

fn is_feed_type(kind: &str) -> bool {
    kind.contains("rss")
        || kind.contains("atom")
        || kind == "application/feed+json"
        || kind == "application/json"
        || kind == "text/xml"
        || kind == "application/xml"
}

fn common_path_candidates(base_url: &str) -> Vec<String> {
    let Ok(base) = Url::parse(base_url) else {
        return Vec::new();
    };
    COMMON_PATHS
        .iter()
        .filter_map(|path| base.join(path).ok().map(|url| url.to_string()))
        .collect()
}

fn absolutize(base: Option<&Url>, href: &str) -> String {
    match base {
        Some(base) => base
            .join(href)
            .map(|url| url.to_string())
            .unwrap_or_else(|_| href.to_string()),
        None => href.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use crate::feeds::http::testing::FakeClient;
    use super::*;

    const RSS: &str = include_str!("../../tests/fixtures/rss.xml");

    #[tokio::test]
    async fn uses_the_response_when_it_is_already_a_feed() {
        let client = FakeClient::new().feed("https://example.com/feed.xml", RSS);

        let discovered = discover(&client, "https://example.com/feed.xml")
            .await
            .unwrap();

        assert_eq!(discovered.feed_url, "https://example.com/feed.xml");
        assert_eq!(discovered.title.as_deref(), Some("Example Blog"));
        assert_eq!(discovered.provider, FeedProvider::Direct);
    }

    #[tokio::test]
    async fn follows_link_rel_alternate() {
        let page = r#"<html><head>
            <link rel="alternate" type="application/rss+xml" href="/rss.xml">
        </head><body>Blog</body></html>"#;
        let client = FakeClient::new()
            .html("https://example.com/", page)
            .feed("https://example.com/rss.xml", RSS);

        let discovered = discover(&client, "example.com").await.unwrap();

        assert_eq!(discovered.feed_url, "https://example.com/rss.xml");
        assert_eq!(discovered.feed.entries.len(), 4);
    }

    #[tokio::test]
    async fn falls_back_to_common_feed_paths() {
        let client = FakeClient::new()
            .html("https://example.com/", "<html><body>No links</body></html>")
            .feed("https://example.com/feed", RSS);

        let discovered = discover(&client, "https://example.com/").await.unwrap();

        assert_eq!(discovered.feed_url, "https://example.com/feed");
    }

    #[tokio::test]
    async fn probes_the_origin_when_the_page_is_unreachable() {
        let client = FakeClient::new()
            .error("https://example.com/blog/post")
            .feed("https://example.com/rss", RSS);

        let discovered = discover(&client, "https://example.com/blog/post")
            .await
            .unwrap();

        assert_eq!(discovered.feed_url, "https://example.com/rss");
    }

    #[tokio::test]
    async fn probes_the_origin_after_an_http_error() {
        let client = FakeClient::new()
            .route("https://example.com/post", 404, "")
            .feed("https://example.com/atom.xml", RSS);

        let discovered = discover(&client, "https://example.com/post").await.unwrap();

        assert_eq!(discovered.feed_url, "https://example.com/atom.xml");
    }

    #[tokio::test]
    async fn reports_no_feed_when_nothing_matches() {
        let client = FakeClient::new().html("https://example.com/", "<html></html>");

        let error = discover(&client, "https://example.com/").await.unwrap_err();
        assert_eq!(error.kind(), "noFeed");
    }

    #[tokio::test]
    async fn reports_http_status_for_the_starting_page() {
        let client = FakeClient::new().route("https://example.com/", 500, "boom");

        let error = discover(&client, "https://example.com/").await.unwrap_err();
        assert_eq!(error.kind(), "http");
        assert!(error.message().contains("500"));
    }

    #[tokio::test]
    async fn rejects_invalid_addresses() {
        let client = FakeClient::new();
        let error = discover(&client, "ht!tp://nope").await.unwrap_err();
        assert_eq!(error.kind(), "invalidUrl");
    }

    #[test]
    fn normalizes_bare_hosts() {
        let url = normalize_url("example.com/blog").unwrap();
        assert_eq!(url.as_str(), "https://example.com/blog");
    }

    #[tokio::test]
    async fn retries_feedburner_alias_for_feedproxy_urls() {
        let client = FakeClient::new()
            .route("http://feedproxy.google.com/TechCrunch", 404, "not found")
            .feed("https://feeds.feedburner.com/TechCrunch", RSS);

        let discovered = discover(&client, "http://feedproxy.google.com/TechCrunch")
            .await
            .unwrap();

        assert_eq!(
            discovered.feed_url,
            "https://feeds.feedburner.com/TechCrunch"
        );
        assert_eq!(discovered.provider, FeedProvider::Direct);
    }

    #[test]
    fn maps_only_feedproxy_hosts_to_feedburner() {
        let feedproxy = Url::parse("http://feedproxy.google.com/TechCrunch?ref=1").unwrap();
        assert_eq!(
            feedburner_alias(&feedproxy).unwrap().as_str(),
            "https://feeds.feedburner.com/TechCrunch?ref=1"
        );
        assert!(feedburner_alias(&Url::parse("https://example.com/TechCrunch").unwrap()).is_none());
    }

    #[test]
    fn candidate_order_uses_spec_paths() {
        let candidates = common_path_candidates("https://example.com/blog/post");
        assert_eq!(
            candidates,
            vec![
                "https://example.com/feed",
                "https://example.com/rss",
                "https://example.com/atom.xml",
                "https://example.com/feed.xml",
                "https://example.com/rss.xml",
            ]
        );
    }
    const GOOGLE_SEARCH: &str =
        "https://news.google.com/rss/search?q=site%3Aexample.com&hl=en-US&gl=US&ceid=US%3Aen";
    const BING_SEARCH: &str =
        "https://www.bing.com/news/search?q=site%3Aexample.com&format=rss&mkt=en-US";

    #[tokio::test]
    async fn falls_back_to_google_when_the_site_blocks_us() {
        let client = FakeClient::new()
            .route("https://example.com/", 429, "challenge")
            .feed(GOOGLE_SEARCH, RSS);

        let discovered = discover(&client, "https://example.com/").await.unwrap();

        assert_eq!(discovered.provider, FeedProvider::Google);
        assert_eq!(discovered.feed_url, GOOGLE_SEARCH);
        assert_eq!(discovered.title.as_deref(), Some("example.com"));
        assert_eq!(discovered.site_url.as_deref(), Some("https://example.com"));
        assert_eq!(discovered.feed.entries.len(), 4);
    }

    #[tokio::test]
    async fn falls_back_to_bing_when_google_has_nothing() {
        let client = FakeClient::new()
            .route("https://example.com/", 429, "challenge")
            .feed(BING_SEARCH, RSS);

        let discovered = discover(&client, "https://example.com/").await.unwrap();

        assert_eq!(discovered.provider, FeedProvider::Bing);
        assert_eq!(discovered.feed_url, BING_SEARCH);
    }

    #[tokio::test]
    async fn keeps_the_original_error_when_no_search_feed_exists() {
        let client = FakeClient::new().route("https://example.com/", 429, "challenge");

        let error = discover(&client, "https://example.com/").await.unwrap_err();

        assert_eq!(error.kind(), "http");
        assert!(error.message().contains("429"));
    }
}
