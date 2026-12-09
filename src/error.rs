use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("Authentication failed: {0}")]
    Auth(String),

    #[error("API request failed: {0}")]
    Request(#[from] reqwest::Error),

    /// A non-2xx response. For a rejected Protect WebSocket upgrade, `body`
    /// holds only the bytes that arrived with the headers, so it can be empty
    /// or cut off.
    #[error("API request failed with status {status}: {body}")]
    Api { status: u16, body: String },

    #[error("Response parsing failed: {0}")]
    Parse(String),

    /// The controller returned a page at an unexpected offset.
    #[error("Requested page offset {requested}, got {received}")]
    Pagination { requested: usize, received: usize },

    #[error("Request body serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid header value: {0}")]
    InvalidHeader(#[from] reqwest::header::InvalidHeaderValue),

    #[error("Endpoint not found: {0}")]
    NotFound(String),

    #[error("Invalid state: {0}")]
    InvalidState(String),

    #[error("CSRF token missing")]
    MissingCsrfToken,

    #[error("URL parsing failed: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("WebSocket error: {0}")]
    WebSocket(String),

    /// Building the TLS configuration failed, e.g. no CA certificates could
    /// be loaded from the system trust store for a strict client.
    #[error("TLS setup failed: {0}")]
    Tls(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
