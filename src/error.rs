use std::time::Duration;

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// All failures produced by this SDK, split by where they originate:
/// local validation, upstream business codes, HTTP status, transport, or decoding.
///
/// Use [`Error::is_retryable`] to decide whether a request is worth resending.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The [`ClientBuilder`](crate::ClientBuilder) was given an unusable option
    /// (empty API key, zero timeout, malformed base URL, …).
    #[error("invalid client config: {0}")]
    InvalidConfig(String),

    /// Request parameters were rejected by client-side validation before any
    /// network call (bad ticker code, inverted date range, out-of-range page, …).
    #[error("{context}: {reason}")]
    InvalidRequest { context: String, reason: String },

    /// The API returned a non-zero business `code`. Carries the upstream
    /// `request_id` (when present) and the endpoint `path` for support tickets.
    #[error("[{path}] fuyao API error {code}: {} (request_id={})",
            message.as_deref().unwrap_or("<none>"),
            request_id.as_deref().unwrap_or("<missing>"))]
    Api {
        code: ErrorCode,
        message: Option<String>,
        request_id: Option<String>,
        path: String,
    },

    /// A non-success HTTP status arrived outside the normal `{code, message}` envelope.
    #[error("[{path}] unexpected HTTP status {}",
            status.map_or_else(|| "<none>".into(), |s| s.to_string()))]
    Http {
        path: String,
        status: Option<u16>,
        detail: Option<String>,
    },

    /// The request exceeded the configured per-request timeout.
    #[error("[{path}] request timed out after {timeout:?}")]
    Timeout { path: String, timeout: Duration },

    /// The connection could not be established (DNS, TLS, refused, …).
    #[error("[{path}] connect failed: {source}")]
    Connect {
        path: String,
        source: reqwest::Error,
    },

    /// The body arrived but did not match the expected schema.
    /// [`response_snippet`](Self::response_snippet) holds a truncated copy of the payload.
    #[error("[{path}] failed to decode response (status {status}): {source}")]
    Decode {
        path: String,
        status: u16,
        source: serde_json::Error,
        snippet: String,
    },

    /// The server reported success but sent `data: null`, which the SDK treats as an
    /// error so silent rate-limit degradation cannot pass as empty results.
    #[error("[{path}] server returned code=0 with null data")]
    EmptyData { path: String },

    /// The response body was not the documented `{code, message, data}` envelope
    /// (e.g. an HTML error page from an intermediate proxy).
    #[error("[{path}] malformed response (missing numeric \"code\")")]
    MalformedResponse { path: String },
}

impl Error {
    /// Reports whether resending the request has a reasonable chance of success:
    /// transport errors and the retryable upstream codes (see [`ErrorCode::is_retryable`]).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Timeout { .. } | Self::Connect { .. } => true,
            Self::Api { code, .. } => code.is_retryable(),
            _ => false,
        }
    }

    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Self::Api { request_id, .. } => request_id.as_deref(),
            _ => None,
        }
    }

    /// The endpoint path of the failed request, when the error occurred after
    /// the request was built (i.e. for everything except [`Error::InvalidConfig`]
    /// and [`Error::InvalidRequest`]).
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::Api { path, .. }
            | Self::Http { path, .. }
            | Self::Timeout { path, .. }
            | Self::Connect { path, .. }
            | Self::Decode { path, .. }
            | Self::EmptyData { path }
            | Self::MalformedResponse { path } => Some(path),
            Self::InvalidConfig(_) | Self::InvalidRequest { .. } => None,
        }
    }

    /// A truncated excerpt of the offending response body, available for
    /// [`Error::Decode`] and [`Error::Http`].
    #[must_use]
    pub fn response_snippet(&self) -> Option<&str> {
        match self {
            Self::Decode { snippet, .. } if !snippet.is_empty() => Some(snippet),
            Self::Http {
                detail: Some(detail),
                ..
            } if !detail.is_empty() => Some(detail),
            _ => None,
        }
    }

    pub(crate) fn invalid(context: &str, reason: impl Into<String>) -> Self {
        Self::InvalidRequest {
            context: (*context).to_owned(),
            reason: reason.into(),
        }
    }
}

/// Upstream business code carried in the API response envelope.
///
/// Known codes are exposed as associated constants; unknown values are preserved
/// as-is so new server-side codes never break decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ErrorCode(pub i32);

impl ErrorCode {
    /// `0` — success.
    pub const OK: Self = Self(0);
    /// `1001` — a required parameter is missing.
    pub const MISSING_PARAM: Self = Self(1001);
    /// `1002` — a parameter has the wrong format.
    pub const INVALID_PARAM_FORMAT: Self = Self(1002);
    /// `1003` — a parameter value is out of the allowed range.
    pub const PARAM_OUT_OF_RANGE: Self = Self(1003);
    /// `1004` — conflicting parameters (e.g. financial statements given both
    /// `start`/`end` and `limit`, or a fund `thscode` suffix inconsistent with `fund_type`).
    pub const PARAM_CONFLICT: Self = Self(1004);
    /// `2001` — unauthenticated: `X-api-key` missing or invalid.
    pub const UNAUTHENTICATED: Self = Self(2001);
    /// `2003` — forbidden: the API key lacks the capability for this endpoint.
    pub const FORBIDDEN: Self = Self(2003);
    /// `3001` — the ticker does not exist.
    pub const TICKER_NOT_FOUND: Self = Self(3001);
    /// `3002` — the requested data is not ready yet.
    pub const DATA_NOT_READY: Self = Self(3002);
    /// `3004` — the ticker type does not support this capability
    /// (e.g. calling fund price endpoints with a non-ETF code).
    pub const UNSUPPORTED_CAPABILITY: Self = Self(3004);
    /// `4001` — rate limited (QPS exceeded).
    pub const RATE_LIMITED: Self = Self(4001);
    /// `5001` — internal server error.
    pub const INTERNAL_ERROR: Self = Self(5001);
    /// `5002` — the upstream service timed out.
    pub const UPSTREAM_TIMEOUT: Self = Self(5002);
    /// `5003` — the data source is unavailable.
    pub const UPSTREAM_UNAVAILABLE: Self = Self(5003);

    /// Codes where a retry (after backoff) is worthwhile: rate limiting and the
    /// transient `5xxx` family.
    #[must_use]
    pub fn is_retryable(self) -> bool {
        matches!(self.0, 4001 | 5001 | 5002 | 5003)
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<i32> for ErrorCode {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<ErrorCode> for i32 {
    fn from(value: ErrorCode) -> Self {
        value.0
    }
}

impl<'de> serde::Deserialize<'de> for ErrorCode {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        i32::deserialize(deserializer).map(Self)
    }
}

impl serde::Serialize for ErrorCode {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i32(self.0)
    }
}
