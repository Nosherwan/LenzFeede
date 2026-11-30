use std::fmt;

use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Every failure surfaced to the frontend. Serialized as `{ kind, message }`.
#[derive(Debug, Clone)]
pub enum AppError {
    InvalidUrl(String),
    InvalidInput(String),
    Unreachable(String),
    Timeout,
    Http(u16),
    NoFeed,
    InvalidFeed(String),
    DuplicateSource,
    NotFound(String),
    Db(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn db(error: impl fmt::Display) -> Self {
        AppError::Db(error.to_string())
    }

    pub fn kind(&self) -> &'static str {
        match self {
            AppError::InvalidUrl(_) => "invalidUrl",
            AppError::InvalidInput(_) => "invalidInput",
            AppError::Unreachable(_) => "unreachable",
            AppError::Timeout => "timeout",
            AppError::Http(_) => "http",
            AppError::NoFeed => "noFeed",
            AppError::InvalidFeed(_) => "invalidFeed",
            AppError::DuplicateSource => "duplicateSource",
            AppError::NotFound(_) => "notFound",
            AppError::Db(_) => "database",
        }
    }

    pub fn message(&self) -> String {
        match self {
            AppError::InvalidUrl(reason) => {
                if reason == "the address is empty" {
                    "Enter a website address, such as https://example.com.".to_string()
                } else if reason.contains("only http") {
                    "Use an http:// or https:// web address.".to_string()
                } else if reason.contains("host") {
                    "That address is missing a website name.".to_string()
                } else {
                    "That doesn’t look like a web address. Try a full URL such as https://example.com."
                        .to_string()
                }
            }
            AppError::InvalidInput(reason) => reason.clone(),
            AppError::Unreachable(reason) => {
                let reason = reason.to_ascii_lowercase();
                if reason.contains("certificate") {
                    "Couldn’t make a secure connection to the site.".to_string()
                } else if reason.contains("dns") || reason.contains("resolve") {
                    "The site’s address couldn’t be found. Check the feed URL.".to_string()
                } else {
                    "Couldn’t reach the site. Check your internet connection, then try again."
                        .to_string()
                }
            }
            AppError::Timeout => {
                "The site didn’t respond in time. It may be down or slow; try again in a moment."
                    .to_string()
            }
            AppError::Http(401) => {
                "The site requires a sign-in (HTTP 401), so its feed can’t be read.".to_string()
            }
            AppError::Http(403) => {
                "The site refused access (HTTP 403). It may block feed readers.".to_string()
            }
            AppError::Http(404) => {
                "This feed isn’t available (HTTP 404). It may have moved or been discontinued. \
                 You can remove the source or try adding its site address again."
                    .to_string()
            }
            AppError::Http(410) => {
                "This feed has been discontinued (HTTP 410). Its saved articles are still \
                 available; you can remove the source."
                    .to_string()
            }
            AppError::Http(429) => {
                "The site is checking for bots (HTTP 429). Wait a few minutes, then try again."
                    .to_string()
            }
            AppError::Http(status) if (500..=599).contains(status) => format!(
                "The site is having temporary problems (HTTP {status}). Try again later."
            ),
            AppError::Http(status) => {
                format!("The site returned an unexpected response (HTTP {status}).")
            }
            AppError::NoFeed => {
                "We couldn’t find an RSS feed at that address. Try the site’s home page or paste the feed URL directly."
                    .to_string()
            }
            AppError::InvalidFeed(reason) => {
                let _ = reason;
                #[cfg(debug_assertions)]
                eprintln!("invalid feed: {reason}");
                "That address didn’t return a readable feed. It may have moved or stopped publishing RSS."
                    .to_string()
            }
            AppError::DuplicateSource => "That feed is already in your sources.".to_string(),
            AppError::NotFound(reason) => reason.clone(),
            AppError::Db(reason) => {
                let _ = reason;
                #[cfg(debug_assertions)]
                eprintln!("database error: {reason}");
                "The app couldn’t read its local data. Restart the app and try again.".to_string()
            }
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        AppError::db(error)
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("message", &self.message())?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discontinued_feeds_get_specific_reassuring_copy() {
        let message = AppError::Http(410).message();
        assert!(message.contains("discontinued"));
        assert!(message.contains("saved articles"));
    }

    #[test]
    fn missing_feeds_mention_moving_and_next_steps() {
        let message = AppError::Http(404).message();
        assert!(message.contains("moved or been discontinued"));
        assert!(message.contains("remove the source"));
    }

    #[test]
    fn server_errors_are_described_as_temporary() {
        let message = AppError::Http(503).message();
        assert!(message.contains("temporary problems"));
        assert!(message.contains("503"));
    }
}
