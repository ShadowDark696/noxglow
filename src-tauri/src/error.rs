use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
    #[error("no active media session")]
    NoSession,
    #[error("source not configured: {0}")]
    NotConfigured(String),
    #[error("unknown source: {0}")]
    UnknownSource(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("tauri error: {0}")]
    Tauri(#[from] tauri::Error),
    #[error("image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("audio error: {0}")]
    Audio(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Message(_) => "message",
            Self::NoSession => "no-session",
            Self::NotConfigured(_) => "not-configured",
            Self::UnknownSource(_) => "unknown-source",
            Self::InvalidInput(_) => "invalid-input",
            Self::Network(_) => "network",
            Self::Database(_) => "database",
            Self::Io(_) => "io",
            Self::Json(_) => "json",
            Self::Tauri(_) => "tauri",
            Self::Image(_) => "image",
            Self::Audio(_) => "audio",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut payload = serializer.serialize_struct("AppError", 2)?;
        payload.serialize_field("code", self.code())?;
        payload.serialize_field("message", &self.to_string())?;
        payload.end()
    }
}

impl From<String> for AppError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}

impl From<&str> for AppError {
    fn from(value: &str) -> Self {
        Self::Message(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_reach_the_frontend_with_code_and_message() {
        let error = AppError::NotConfigured("lastfm".into());
        let payload = serde_json::to_value(&error).expect("serialize");
        assert_eq!(payload["code"], "not-configured");
        assert_eq!(payload["message"], "source not configured: lastfm");
    }

    #[test]
    fn io_errors_keep_their_kind() {
        let error: AppError = std::io::Error::new(std::io::ErrorKind::NotFound, "gone").into();
        assert_eq!(error.code(), "io");
        assert!(error.to_string().contains("gone"));
    }

    #[test]
    fn network_errors_are_marked() {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let error = AppError::Network(
            reqwest::Client::builder()
                .build()
                .expect("client")
                .get("not a url")
                .build()
                .expect_err("invalid url"),
        );
        assert_eq!(error.code(), "network");
    }
}
