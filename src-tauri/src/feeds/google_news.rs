use reqwest::Url;
use scraper::{Html, Selector};
use serde_json::{Value, json};

use super::http::HttpClient;

const BATCH_URL: &str = "https://news.google.com/_/DotsSplashUi/data/batchexecute";
const ARTICLE_BASE: &str = "https://news.google.com/rss/articles";

/// Google News RSS links contain an opaque article id, not the publisher URL.
/// Resolve it through the page signature plus Google's batchexecute endpoint.
pub async fn resolve(http: &dyn HttpClient, source_url: &str) -> Option<String> {
    let id = article_id(source_url)?;
    let page_url = params_url(source_url, &id)?;
    let page = http.get_page(&page_url).await.ok()?;
    if !(200..=299).contains(&page.status) {
        return None;
    }

    let (signature, timestamp) = parse_signature(&page.body)?;
    let body = build_batch_body(&id, &timestamp, &signature);
    let batch = http.post_form(BATCH_URL, &body).await.ok()?;
    if !(200..=299).contains(&batch.status) {
        return None;
    }

    parse_batch(&batch.body)
}

pub fn is_google_news_url(url: &str) -> bool {
    article_id(url).is_some()
}

fn article_id(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;
    if url.host_str()? != "news.google.com" {
        return None;
    }

    let segments = url.path_segments()?.collect::<Vec<_>>();
    let len = segments.len();
    if len < 2 || !matches!(segments[len - 2], "articles" | "read") {
        return None;
    }

    let id = segments[len - 1].trim();
    (!id.is_empty()).then(|| id.to_string())
}

fn params_url(source_url: &str, id: &str) -> Option<String> {
    let mut url = Url::parse(ARTICLE_BASE).ok()?;
    url.path_segments_mut().ok()?.push(id);

    let source = Url::parse(source_url).ok();
    let query = source.as_ref().map(Url::query_pairs);
    let value = |name: &str, fallback: &str| {
        query
            .as_ref()
            .and_then(|pairs| {
                pairs
                    .clone()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.into_owned())
            })
            .unwrap_or_else(|| fallback.to_string())
    };

    url.query_pairs_mut()
        .append_pair("hl", &value("hl", "en-US"))
        .append_pair("gl", &value("gl", "US"))
        .append_pair("ceid", &value("ceid", "US:en"));
    Some(url.to_string())
}

fn parse_signature(html: &str) -> Option<(String, String)> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("[data-n-a-sg]").ok()?;

    document.select(&selector).find_map(|element| {
        let signature = element.value().attr("data-n-a-sg")?.trim();
        let timestamp = element.value().attr("data-n-a-ts")?.trim();
        (!signature.is_empty() && !timestamp.is_empty())
            .then(|| (signature.to_string(), timestamp.to_string()))
    })
}

fn build_batch_body(id: &str, timestamp: &str, signature: &str) -> String {
    let context = json!([
        [
            "X",
            "X",
            ["X", "X"],
            null,
            null,
            1,
            1,
            "US:en",
            null,
            1,
            null,
            null,
            null,
            null,
            null,
            0,
            1
        ],
        "X",
        "X",
        1,
        [1, 1, 1],
        1,
        1,
        null,
        0,
        0,
        null,
        0
    ]);
    let timestamp = timestamp
        .parse::<i64>()
        .map(Value::from)
        .unwrap_or_else(|_| Value::from(timestamp));

    let inner = json!(["garturlreq", context, id, timestamp, signature]);
    let request = json!([[["Fbv4je", inner.to_string(), null, "0"]]]);
    format!("f.req={}", form_encode(&request.to_string()))
}

fn form_encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    encoded
}

fn parse_batch(body: &str) -> Option<String> {
    let body = body
        .split_once(")]}'")
        .map(|(_, rest)| rest)
        .unwrap_or(body)
        .trim();
    let rows: Value = serde_json::from_str(body).ok()?;

    for row in rows.as_array()? {
        if row.get(0).and_then(Value::as_str) != Some("wrb.fr") {
            continue;
        }
        let payload = match row.get(2)? {
            Value::String(payload) => serde_json::from_str::<Value>(payload).ok()?,
            payload => payload.clone(),
        };
        let payload = payload.as_array()?;
        if payload.first().and_then(Value::as_str) != Some("garturlres") {
            continue;
        }
        let url = payload.get(1)?.as_str()?;
        if publisher_url(url) {
            return Some(url.to_string());
        }
    }

    None
}

fn publisher_url(url: &str) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some_and(|host| host != "news.google.com")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeds::http::testing::FakeClient;

    const SOURCE: &str = "https://news.google.com/rss/articles/ABC?oc=5&hl=en-AU&gl=AU&ceid=AU:en";
    const PARAMS: &str = "https://news.google.com/rss/articles/ABC?hl=en-AU&gl=AU&ceid=AU%3Aen";
    const PAGE: &str = r#"
        <html><body><c-wiz><div jscontroller="x"
            data-n-a-sg="sig-value" data-n-a-ts="1796201046"></div></c-wiz></body></html>
    "#;
    const BATCH: &str = r#")]}'

[["wrb.fr","Fbv4je","[\"garturlres\",\"https://venturebeat.com/story\",1]",null,null,null,"0"],["di",34]]
"#;

    #[test]
    fn identifies_and_params_google_news_links() {
        assert_eq!(article_id(SOURCE).as_deref(), Some("ABC"));
        assert!(is_google_news_url(SOURCE));
        assert!(!is_google_news_url("https://venturebeat.com/story"));
        assert_eq!(params_url(SOURCE, "ABC").as_deref(), Some(PARAMS));
    }

    #[test]
    fn builds_and_parses_the_google_batch_request() {
        let body = build_batch_body("ABC", "1796201046", "sig-value");
        assert!(body.starts_with("f.req="));
        assert!(body.contains("garturlreq"));
        assert_eq!(
            parse_batch(BATCH).as_deref(),
            Some("https://venturebeat.com/story")
        );
        assert_eq!(parse_batch("not json"), None);
    }

    #[tokio::test]
    async fn resolves_a_google_news_article_to_the_publisher() {
        let http = FakeClient::new()
            .html(PARAMS, PAGE)
            .post_route(BATCH_URL, 200, BATCH);

        let resolved = resolve(&http, SOURCE).await;
        assert_eq!(resolved.as_deref(), Some("https://venturebeat.com/story"));
    }
}
