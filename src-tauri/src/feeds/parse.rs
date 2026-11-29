use std::collections::HashMap;

use feed_rs::model::{Entry, Link};
use quick_xml::events::Event;
use quick_xml::Reader;
use reqwest::Url;
use scraper::{Html, Selector};

use crate::error::{AppError, AppResult};

const SUMMARY_LIMIT: usize = 400;

#[derive(Debug, Clone, Default)]
pub struct ParsedFeed {
    pub title: Option<String>,
    pub site_url: Option<String>,
    pub entries: Vec<ParsedEntry>,
}

#[derive(Debug, Clone)]
pub struct ParsedEntry {
    pub external_id: String,
    pub title: String,
    pub link: String,
    pub summary: String,
    pub content: String,
    pub image_url: Option<String>,
    pub published_at: Option<i64>,
}

pub fn parse_feed(bytes: &[u8], base_url: &str) -> AppResult<ParsedFeed> {
    let feed = feed_rs::parser::parse(bytes).map_err(|error| AppError::InvalidFeed(error.to_string()))?;
    let base = Url::parse(base_url).ok();
    let index_images = bing_news_images(&String::from_utf8_lossy(bytes));

    let title = feed
        .title
        .as_ref()
        .map(|text| plain(&text.content))
        .filter(|title| !title.is_empty());

    let site_url = site_link(&feed.links);

    let entries = feed
        .entries
        .iter()
        .filter_map(|entry| convert_entry(entry, base.as_ref(), &index_images))
        .collect();

    Ok(ParsedFeed {
        title,
        site_url,
        entries,
    })
}

fn convert_entry(
    entry: &Entry,
    base: Option<&Url>,
    index_images: &HashMap<String, String>,
) -> Option<ParsedEntry> {
    let raw_link = preferred_link(&entry.links).unwrap_or_default();
    let raw_link = if raw_link.trim().is_empty() {
        entry.id.trim().to_string()
    } else {
        raw_link
    };
    let link = absolutize(base, &raw_link);
    if !(link.starts_with("http://") || link.starts_with("https://")) {
        return None;
    }

    let external_id = if entry.id.trim().is_empty() {
        link.clone()
    } else {
        entry.id.trim().to_string()
    };

    let title = entry
        .title
        .as_ref()
        .map(|text| plain(&text.content))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| "Untitled".to_string());

    let content = entry
        .content
        .as_ref()
        .and_then(|content| content.body.clone())
        .or_else(|| entry.summary.as_ref().map(|text| text.content.clone()))
        .unwrap_or_default();

    let summary_html = entry
        .summary
        .as_ref()
        .map(|text| text.content.as_str())
        .unwrap_or(content.as_str());
    let summary = truncate(&plain(summary_html), SUMMARY_LIMIT);

    let entry_base = Url::parse(&link).ok().or_else(|| base.cloned());
    let image_url = media_image(entry)
        .or_else(|| first_image(&content, entry_base.as_ref()))
        .or_else(|| first_image(summary_html, entry_base.as_ref()))
        .or_else(|| index_images.get(&link).cloned())
        .or_else(|| index_images.get(entry.id.trim()).cloned());

    let published_at = entry
        .published
        .as_ref()
        .or(entry.updated.as_ref())
        .map(|date| date.timestamp().as_millisecond());

    Some(ParsedEntry {
        external_id,
        title,
        link,
        summary,
        content,
        image_url,
        published_at,
    })
}

fn preferred_link(links: &[Link]) -> Option<String> {
    let html = links.iter().find(|link| {
        let is_alternate = link
            .rel
            .as_deref()
            .map(|rel| rel == "alternate")
            .unwrap_or(true);
        let is_html = link
            .media_type
            .as_deref()
            .map(|kind| kind.starts_with("text/html") || kind == "application/xhtml+xml")
            .unwrap_or(true);
        is_alternate && is_html
    });

    html.or_else(|| {
        links
            .iter()
            .find(|link| link.rel.is_none() || link.rel.as_deref() == Some("alternate"))
    })
    .map(|link| link.href.clone())
}

fn site_link(links: &[Link]) -> Option<String> {
    preferred_link(links)
}

/// Bing News RSS adds a non-standard `<News:Image>` per item. feed-rs ignores
/// foreign namespaces, so pick those up separately and key them by link/guid.
fn bing_news_images(xml: &str) -> HashMap<String, String> {
    #[derive(Clone, Copy, PartialEq)]
    enum Capture {
        None,
        Link,
        Guid,
        Image,
    }

    fn append(capture: Capture, link: &mut String, guid: &mut String, image: &mut String, value: &str) {
        match capture {
            Capture::Link => link.push_str(value),
            Capture::Guid => guid.push_str(value),
            Capture::Image => image.push_str(value),
            Capture::None => {}
        }
    }

    let mut images = HashMap::new();
    let mut reader = Reader::from_str(xml);
    let mut link = String::new();
    let mut guid = String::new();
    let mut image = String::new();
    let mut capture = Capture::None;
    let mut in_item = false;

    loop {
        let event = match reader.read_event() {
            Ok(Event::Eof) | Err(_) => break,
            Ok(event) => event,
        };

        match event {
            Event::Start(start) => match start.name().as_ref() {
                "item" => {
                    in_item = true;
                    link.clear();
                    guid.clear();
                    image.clear();
                    capture = Capture::None;
                }
                "link" => capture = Capture::Link,
                "guid" => capture = Capture::Guid,
                name if name.eq_ignore_ascii_case("News:Image") => capture = Capture::Image,
                _ => {}
            },
            Event::Empty(start) => {
                if start.name().as_ref().eq_ignore_ascii_case("News:Image") {
                    for attribute in start.attributes().flatten() {
                        if attribute.key.as_ref().eq_ignore_ascii_case("url") {
                            image = quick_xml::escape::unescape(&attribute.value)
                                .map(|value| value.into_owned())
                                .unwrap_or_else(|_| attribute.value.to_string());
                        }
                    }
                }
            }
            Event::Text(text) => {
                if in_item {
                    let value = text.xml10_content().into_owned();
                    append(capture, &mut link, &mut guid, &mut image, &value);
                }
            }
            Event::CData(data) => {
                if in_item {
                    let value = data.xml10_content().into_owned();
                    append(capture, &mut link, &mut guid, &mut image, &value);
                }
            }
            Event::GeneralRef(reference) => {
                if in_item {
                    if let Some(value) =
                        quick_xml::escape::resolve_predefined_entity(reference.as_ref())
                    {
                        append(capture, &mut link, &mut guid, &mut image, value);
                    } else if let Ok(Some(character)) = reference.resolve_char_ref() {
                        let mut buffer = [0; 4];
                        append(
                            capture,
                            &mut link,
                            &mut guid,
                            &mut image,
                            character.encode_utf8(&mut buffer),
                        );
                    }
                }
            }
            Event::End(end) => match end.name().as_ref() {
                "link" | "guid" => capture = Capture::None,
                name if name.eq_ignore_ascii_case("News:Image") => capture = Capture::None,
                "item" => {
                    in_item = false;
                    let url = image.trim();
                    let link = link.trim();
                    let guid = guid.trim();
                    if !url.is_empty() && !link.is_empty() {
                        images.insert(link.to_string(), url.to_string());
                    }
                    if !url.is_empty() && !guid.is_empty() {
                        images.insert(guid.to_string(), url.to_string());
                    }
                    capture = Capture::None;
                }
                _ => {}
            },
            _ => {}
        }
    }

    images
}

fn media_image(entry: &Entry) -> Option<String> {
    entry
        .media
        .iter()
        .flat_map(|media| media.content.iter())
        .find(|content| {
            content.url.is_some()
                && content
                    .content_type
                    .as_ref()
                    .map(|kind| kind.to_string().starts_with("image/"))
                    .unwrap_or(false)
        })
        .and_then(|content| content.url.as_ref())
        .map(|url| url.to_string())
}

/// Parse the first usable `<img src>` out of an HTML fragment.
pub fn first_image(html: &str, base: Option<&Url>) -> Option<String> {
    if html.is_empty() {
        return None;
    }
    let document = Html::parse_document(html);
    let selector = Selector::parse("img[src]").ok()?;

    document.select(&selector).find_map(|element| {
        let src = element.value().attr("src")?.trim();
        if src.is_empty() || src.starts_with("data:") {
            return None;
        }
        Some(absolutize(base, src))
    })
}

/// Image for an article page, used lazily for image-less cards. Tries Open
/// Graph, Twitter cards, JSON-LD, then the first plausible inline image.
pub fn article_image(html: &str, base_url: &str) -> Option<String> {
    let document = Html::parse_document(html);
    let base = Url::parse(base_url).ok();

    meta_image(&document, "meta[property='og:image'], meta[name='og:image']", base.as_ref())
        .or_else(|| {
            meta_image(
                &document,
                "meta[property='twitter:image'], meta[name='twitter:image']",
                base.as_ref(),
            )
        })
        .or_else(|| {
            meta_image(&document, "link[rel='image_src']", base.as_ref())
                .or_else(|| link_href_image(&document, base.as_ref()))
        })
        .or_else(|| json_ld_image(&document, base.as_ref()))
        .or_else(|| first_page_image(&document, base.as_ref()))
}

fn meta_image(document: &Html, selector: &str, base: Option<&Url>) -> Option<String> {
    let selector = Selector::parse(selector).ok()?;
    document.select(&selector).find_map(|element| {
        let content = element
            .value()
            .attr("content")
            .or_else(|| element.value().attr("href"))?
            .trim();
        if content.is_empty() || content.starts_with("data:") {
            None
        } else {
            Some(absolutize(base, content))
        }
    })
}

fn link_href_image(document: &Html, base: Option<&Url>) -> Option<String> {
    let selector = Selector::parse("link[rel='image_src']").ok()?;
    document.select(&selector).find_map(|element| {
        let href = element.value().attr("href")?.trim();
        if href.is_empty() {
            None
        } else {
            Some(absolutize(base, href))
        }
    })
}

fn json_ld_image(document: &Html, base: Option<&Url>) -> Option<String> {
    let selector = Selector::parse("script[type='application/ld+json']").ok()?;

    document.select(&selector).find_map(|element| {
        let payload = element.text().collect::<String>();
        let value = serde_json::from_str::<serde_json::Value>(&payload).ok()?;
        find_json_image(&value).map(|url| absolutize(base, &url))
    })
}

fn find_json_image(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(map) => map
            .get("image")
            .and_then(json_image_value)
            .or_else(|| map.values().find_map(find_json_image)),
        serde_json::Value::Array(items) => items.iter().find_map(find_json_image),
        _ => None,
    }
}

fn json_image_value(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(url) if !url.trim().is_empty() => Some(url.clone()),
        serde_json::Value::Object(map) => map
            .get("url")
            .and_then(|url| url.as_str())
            .map(str::to_string),
        serde_json::Value::Array(items) => items.iter().find_map(json_image_value),
        _ => None,
    }
}

fn first_page_image(document: &Html, base: Option<&Url>) -> Option<String> {
    let selector = Selector::parse("img[src]").ok()?;

    document.select(&selector).find_map(|element| {
        let value = element.value();
        let src = value.attr("src")?.trim();
        if src.is_empty() || src.starts_with("data:") {
            return None;
        }

        let hint = format!(
            "{} {}",
            value.attr("class").unwrap_or_default(),
            value.attr("alt").unwrap_or_default()
        )
        .to_ascii_lowercase();
        if ["logo", "icon", "avatar", "sprite", "emoji"]
            .iter()
            .any(|word| hint.contains(word))
        {
            return None;
        }

        let width = value.attr("width").and_then(|width| width.parse::<u32>().ok());
        if width.is_some_and(|width| width < 200) {
            return None;
        }

        Some(absolutize(base, src))
    })
}

/// Convert feed markup to single-line plain text.
pub fn plain(html: &str) -> String {
    if !html.contains('<') {
        return collapse(html);
    }

    let document = Html::parse_document(html);
    let text = document
        .root_element()
        .text()
        .collect::<Vec<_>>()
        .join(" ");
    collapse(&text)
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate(text: &str, limit: usize) -> String {
    let mut out: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        out.push('…');
    }
    out
}

fn absolutize(base: Option<&Url>, href: &str) -> String {
    let href = href.trim();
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
    use super::*;

    const RSS: &str = include_str!("../../tests/fixtures/rss.xml");
    const ATOM: &str = include_str!("../../tests/fixtures/atom.xml");
    const JSON_FEED: &str = include_str!("../../tests/fixtures/jsonfeed.json");
    const BING: &str = include_str!("../../tests/fixtures/bing.xml");

    #[test]
    fn parses_rss_entries_and_prefers_media_images() {
        let feed = parse_feed(RSS.as_bytes(), "https://example.com/feed.xml").unwrap();

        assert_eq!(feed.title.as_deref(), Some("Example Blog"));
        assert_eq!(feed.site_url.as_deref(), Some("https://example.com/"));
        assert_eq!(feed.entries.len(), 4);

        let first = &feed.entries[0];
        assert_eq!(first.title, "First & Best");
        assert_eq!(first.link, "https://example.com/first");
        assert_eq!(first.external_id, "post-1");
        assert_eq!(first.summary, "Hello world summary");
        assert_eq!(
            first.image_url.as_deref(),
            Some("https://cdn.example.com/cover.jpg")
        );
        assert!(first.published_at.unwrap() > 0);
    }

    #[test]
    fn falls_back_to_first_content_image() {
        let feed = parse_feed(RSS.as_bytes(), "https://example.com/feed.xml").unwrap();
        assert_eq!(
            feed.entries[1].image_url.as_deref(),
            Some("https://cdn.example.com/two.jpg")
        );
    }

    #[test]
    fn ignores_audio_enclosures_and_handles_relative_images() {
        let feed = parse_feed(RSS.as_bytes(), "https://example.com/feed.xml").unwrap();
        assert_eq!(feed.entries[2].image_url, None);
        assert_eq!(
            feed.entries[3].image_url.as_deref(),
            Some("https://example.com/images/four.jpg")
        );
    }

    #[test]
    fn parses_atom_and_resolves_relative_links() {
        let feed = parse_feed(ATOM.as_bytes(), "https://atom.example.com/feed.xml").unwrap();

        assert_eq!(feed.title.as_deref(), Some("Atom Site"));
        let entry = &feed.entries[0];
        assert_eq!(entry.title, "Atom post");
        assert_eq!(entry.link, "https://atom.example.com/a1");
        assert_eq!(
            entry.image_url.as_deref(),
            Some("https://atom.example.com/a1.png")
        );
    }

    #[test]
    fn reads_bing_news_images() {
        let feed = parse_feed(BING.as_bytes(), "https://www.bing.com/news").unwrap();

        assert_eq!(feed.entries.len(), 2);
        assert_eq!(
            feed.entries[0].image_url.as_deref(),
            Some("https://www.bing.com/th?id=abc&pid=News")
        );
        assert_eq!(feed.entries[1].image_url, None);
    }

    #[test]
    fn parses_json_feed() {
        let feed = parse_feed(JSON_FEED.as_bytes(), "https://json.example.com/feed.json").unwrap();

        assert_eq!(feed.title.as_deref(), Some("JSON Feed"));
        let entry = &feed.entries[0];
        assert_eq!(entry.title, "JSON one");
        assert_eq!(entry.link, "https://json.example.com/j1");
        assert!(entry.published_at.unwrap() > 0);
    }

    #[test]
    fn strips_html_and_collapses_whitespace() {
        let text = plain("<p>Hello   <b>world</b></p>\n<p>Again</p>");
        assert_eq!(text, "Hello world Again");
        assert_eq!(plain("  plain\n text "), "plain text");
    }

    #[test]
    fn extracts_og_image_and_resolves_it() {
        let html = r#"<html><head><meta property="og:image" content="/cover.png"></head></html>"#;
        assert_eq!(
            article_image(html, "https://example.com/post/1").as_deref(),
            Some("https://example.com/cover.png")
        );
        assert_eq!(article_image("<html></html>", "https://example.com"), None);
    }

    #[test]
    fn falls_back_to_twitter_json_ld_and_page_images() {
        let twitter = r#"<meta name="twitter:image" content="https://cdn.example.com/t.jpg">"#;
        assert_eq!(
            article_image(twitter, "https://example.com/a").as_deref(),
            Some("https://cdn.example.com/t.jpg")
        );

        let json_ld = r#"<script type="application/ld+json">
            {"@type":"Article","image":{"url":"https://cdn.example.com/j.jpg"}}
        </script>"#;
        assert_eq!(
            article_image(json_ld, "https://example.com/a").as_deref(),
            Some("https://cdn.example.com/j.jpg")
        );

        let page = r#"<img class="site-logo" src="/logo.png"><img src="/hero.jpg">"#;
        assert_eq!(
            article_image(page, "https://example.com/a").as_deref(),
            Some("https://example.com/hero.jpg")
        );
    }

    #[test]
    fn ignores_data_uri_images() {
        assert_eq!(
            first_image(r#"<img src="data:image/png;base64,abc">"#, None),
            None
        );
    }

    #[test]
    fn rejects_malformed_feed() {
        let error = parse_feed(b"not xml at all", "https://example.com").unwrap_err();
        assert_eq!(error.kind(), "invalidFeed");
    }

    #[test]
    fn truncates_long_summaries() {
        let html = format!("<p>{}</p>", "word ".repeat(200));
        let text = truncate(&plain(&html), SUMMARY_LIMIT);
        assert_eq!(text.chars().count(), SUMMARY_LIMIT + 1);
        assert!(text.ends_with('…'));
    }
}
