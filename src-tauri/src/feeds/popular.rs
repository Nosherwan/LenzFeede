use std::collections::HashSet;

use reqwest::Url;
use scraper::{Html, Selector};

use super::http::HttpClient;
use crate::error::{AppError, AppResult};
use crate::models::PopularFeed;

pub const POPULAR_URL: &str = "https://feeder.co/knowledge-base/rss-content/popular-rss-feeds/";

/// Fetch the live top-100 list from Feeder. The ranking changes daily, so this
/// is intentionally not cached in the database.
pub async fn fetch_popular<H: HttpClient + ?Sized>(http: &H) -> AppResult<Vec<PopularFeed>> {
    let response = http.get(POPULAR_URL).await?;
    if !(200..=299).contains(&response.status) {
        return Err(AppError::NotFound(format!(
            "Feeder’s popular feed list is unavailable right now (HTTP {}). Try again later.",
            response.status
        )));
    }

    let feeds = parse_popular(&response.body, POPULAR_URL);
    if feeds.is_empty() {
        return Err(AppError::NotFound(
            "The popular feed list could not be read from Feeder.".to_string(),
        ));
    }
    Ok(feeds)
}

pub fn parse_popular(html: &str, base_url: &str) -> Vec<PopularFeed> {
    let Ok(rows) = Selector::parse("figure.hc-top-feeds tbody tr") else {
        return Vec::new();
    };
    let Ok(rank) = Selector::parse("td.hc-top-feeds__rank") else {
        return Vec::new();
    };
    let Ok(name) = Selector::parse("a.hc-top-feeds__name") else {
        return Vec::new();
    };
    let Ok(icon) = Selector::parse("img") else {
        return Vec::new();
    };
    let Ok(site) = Selector::parse("span.hc-top-feeds__site") else {
        return Vec::new();
    };
    let Ok(feed_url) = Selector::parse("td.hc-top-feeds__url code") else {
        return Vec::new();
    };
    let Ok(base) = Url::parse(base_url) else {
        return Vec::new();
    };

    let document = Html::parse_document(html);
    let mut seen = HashSet::new();
    let mut feeds = Vec::new();

    for row in document.select(&rows) {
        let Some(name_node) = row.select(&name).next() else {
            continue;
        };
        let title = normalized(name_node.text());
        let Some(url_node) = row.select(&feed_url).next() else {
            continue;
        };
        let url = normalized(url_node.text());
        if title.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
            continue;
        }
        if !seen.insert(url.clone()) {
            continue;
        }

        let rank = row
            .select(&rank)
            .next()
            .map(|node| normalized(node.text()))
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let host = row
            .select(&site)
            .next()
            .map(|node| normalized(node.text()))
            .filter(|value| !value.is_empty())
            .or_else(|| Url::parse(&url).ok().and_then(|url| url.host_str().map(str::to_string)))
            .unwrap_or_default();
        let site_url = site_url(&host, &url);
        let icon_url = name_node
            .select(&icon)
            .next()
            .and_then(|node| node.value().attr("src"))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| absolutize(&base, value));

        feeds.push(PopularFeed {
            rank,
            title,
            host,
            feed_url: url,
            site_url,
            icon_url,
        });
    }

    feeds
}

fn normalized<'a>(text: impl Iterator<Item = &'a str>) -> String {
    text.collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn site_url(host: &str, feed_url: &str) -> Option<String> {
    if !host.is_empty() {
        if let Ok(url) = Url::parse(&format!("https://{host}")) {
            return Some(url.origin().ascii_serialization());
        }
    }
    Url::parse(feed_url).ok().map(|url| url.origin().ascii_serialization())
}

fn absolutize(base: &Url, value: &str) -> String {
    if let Ok(url) = Url::parse(value) {
        return url.to_string();
    }
    base.join(value)
        .map(|url| url.to_string())
        .unwrap_or_else(|_| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeds::http::testing::FakeClient;

    const PAGE: &str = r#"
        <html><body>
          <figure class="hc-top-feeds"><table><tbody>
            <tr>
              <td class="hc-top-feeds__rank">1</td>
              <td>
                <a class="hc-top-feeds__name" href="/discover/one">
                  <img src="https://icons.feeder.co/techcrunch.com" alt="">
                  TechCrunch
                </a>
                <span class="hc-top-feeds__site">techcrunch.com</span>
              </td>
              <td class="hc-top-feeds__url"><code>https://techcrunch.com/feed/</code></td>
            </tr>
            <tr>
              <td class="hc-top-feeds__rank">2</td>
              <td>
                <a class="hc-top-feeds__name" href="/discover/two">BBC&nbsp;News</a>
                <span class="hc-top-feeds__site">bbc.co.uk</span>
              </td>
              <td class="hc-top-feeds__url"><code>https://feeds.bbci.co.uk/news/rss.xml?a=1&amp;b=2</code></td>
            </tr>
            <tr>
              <td class="hc-top-feeds__rank">3</td>
              <td><span class="hc-top-feeds__site">broken.example</span></td>
              <td class="hc-top-feeds__url"><code>javascript:alert(1)</code></td>
            </tr>
          </tbody></table></figure>
        </body></html>
    "#;

    #[test]
    fn parses_the_top_feed_table() {
        let feeds = parse_popular(PAGE, POPULAR_URL);

        assert_eq!(feeds.len(), 2);
        assert_eq!(
            feeds[0],
            PopularFeed {
                rank: 1,
                title: "TechCrunch".to_string(),
                host: "techcrunch.com".to_string(),
                feed_url: "https://techcrunch.com/feed/".to_string(),
                site_url: Some("https://techcrunch.com".to_string()),
                icon_url: Some("https://icons.feeder.co/techcrunch.com".to_string()),
            }
        );
        assert_eq!(feeds[1].title, "BBC News");
        assert_eq!(
            feeds[1].feed_url,
            "https://feeds.bbci.co.uk/news/rss.xml?a=1&b=2"
        );
        assert_eq!(feeds[1].site_url.as_deref(), Some("https://bbc.co.uk"));
    }

    #[tokio::test]
    async fn fetches_the_live_page() {
        let client = FakeClient::new().html(POPULAR_URL, PAGE);
        let feeds = fetch_popular(&client).await.unwrap();
        assert_eq!(feeds.len(), 2);
    }

    #[tokio::test]
    async fn reports_http_and_empty_page_errors() {
        let blocked = FakeClient::new().route(POPULAR_URL, 403, "no");
        assert_eq!(fetch_popular(&blocked).await.unwrap_err().kind(), "notFound");

        let empty = FakeClient::new().html(POPULAR_URL, "<html></html>");
        assert_eq!(fetch_popular(&empty).await.unwrap_err().kind(), "notFound");
    }
}
