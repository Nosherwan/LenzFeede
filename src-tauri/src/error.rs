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
            AppError::InvalidUrl(reason) => format!("That is not a valid web address ({reason})."),
            AppError::InvalidInput(reason) => reason.clone(),
            AppError::Unreachable(reason) => format!("The site could not be reached ({reason})."),
            AppError::Timeout => "The site took too long to respond (15 second timeout).".to_string(),
            AppError::Http(403) => "The site refused the request (HTTP 403). It may block feed readers.".to_string(),
            AppError::Http(429) => {
                "The site is blocking automated requests (HTTP 429). That is a bot check, not a missing feed."
                    .to_string()
            }
            AppError::Http(status) => format!("The site responded with HTTP {status}."),
            AppError::NoFeed => {
                "No RSS, Atom, or JSON feed was found at that address.".to_string()
            }
            AppError::InvalidFeed(reason) => format!("That is not a valid feed ({reason})."),
            AppError::DuplicateSource => "That feed is already in your sources.".to_string(),
            AppError::NotFound(reason) => reason.clone(),
            AppError::Db(reason) => format!("The local database could not be read ({reason})."),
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
