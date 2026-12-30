use crate::provider::Provider;

use std::fmt;

pub type Result<T> = std::result::Result<T, HarnessError>;

#[derive(Debug)]
pub enum HarnessError {
    NoInput,
    Env(String),
    Io(std::io::Error),
    Http(ureq::Error),
    Json(serde_json::Error),
    EmptyResponse(Provider),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInput => write!(f, "No input or context received."),
            Self::Env(e) => write!(f, "Environment error: {e}"),
            Self::Io(e) => write!(f, "IO error: {e}"),
            Self::Http(e) => write!(f, "HTTP/Network error: {e}"),
            Self::Json(e) => write!(f, "JSON parse error: {e}"),
            Self::EmptyResponse(p) => write!(f, "No response from {}.", p),
        }
    }
}

impl std::error::Error for HarnessError {}

impl From<std::io::Error> for HarnessError {
    fn from(e: std::io::Error) -> HarnessError {
        Self::Io(e)
    }
}

impl From<ureq::Error> for HarnessError {
    fn from(e: ureq::Error) -> HarnessError {
        Self::Http(e)
    }
}

impl From<serde_json::Error> for HarnessError {
    fn from(e: serde_json::Error) -> HarnessError {
        Self::Json(e)
    }
}

impl HarnessError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::NoInput | Self::Env(_) => 2,
            _ => 1,
        }
    }
}
