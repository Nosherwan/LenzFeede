use reqwest::Url;

use super::discover::Discovered;
use super::http::HttpClient;
use super::parse::parse_feed;
use crate::models::FeedProvider;

const GOOGLE_SEARCH: &str = "https://news.google.com/rss/search";
const BING_SEARCH: &str = "https://www.bing.com/news/search";

/// Last resort when the site itself refuses or publishes no feed.
/// Tries the Google News index first (more items), then Bing News.
pub async fn search<H: HttpClient + ?Sized>(http: &H, site: &Url) -> Option<Discovered> {
    let host = site.host_str()?;
    let site_url = site.origin().ascii_serialization();

    for provider in [FeedProvider::Google, FeedProvider::Bing] {
        let Some(url) = search_url(provider, host) else {
            continue;
        };

        let Ok(response) = http.get(&url).await else {
            continue;
        };
        if !(200..=299).contains(&response.status) {
            continue;
        }

        let Ok(feed) = parse_feed(response.body.as_bytes(), &response.final_url) else {
            continue;
        };
        if feed.entries.is_empty() {
            continue;
        }

        return Some(Discovered {
            feed_url: response.final_url,
            title: Some(host.to_string()),
            site_url: Some(site_url.clone()),
            provider,
            feed,
        });
    }

    None
}

fn search_url(provider: FeedProvider, host: &str) -> Option<String> {
    let query = format!("site:{host}");

    match provider {
        FeedProvider::Google => {
            let mut url = Url::parse(GOOGLE_SEARCH).ok()?;
            url.query_pairs_mut()
                .append_pair("q", &query)
                .append_pair("hl", "en-US")
                .append_pair("gl", "US")
                .append_pair("ceid", "US:en");
            Some(url.to_string())
        }
        FeedProvider::Bing => {
            let mut url = Url::parse(BING_SEARCH).ok()?;
            url.query_pairs_mut()
                .append_pair("q", &query)
                .append_pair("format", "rss")
                .append_pair("mkt", "en-US");
            Some(url.to_string())
        }
        FeedProvider::Direct => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index_search_urls() {
        assert_eq!(
            search_url(FeedProvider::Google, "example.com").unwrap(),
            "https://news.google.com/rss/search?q=site%3Aexample.com&hl=en-US&gl=US&ceid=US%3Aen"
        );
        assert_eq!(
            search_url(FeedProvider::Bing, "example.com").unwrap(),
            "https://www.bing.com/news/search?q=site%3Aexample.com&format=rss&mkt=en-US"
        );
        assert!(search_url(FeedProvider::Direct, "example.com").is_none());
    }
}
