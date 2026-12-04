use std::time::Duration;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid client config: {0}")]
    InvalidConfig(String),

    #[error("{context}: {reason}")]
    InvalidRequest { context: String, reason: String },

    #[error("[{path}] fuyao API error {code}: {} (request_id={})",
            message.as_deref().unwrap_or("<none>"),
            request_id.as_deref().unwrap_or("<missing>"))]
    Api {
        code: ErrorCode,
        message: Option<String>,
        request_id: Option<String>,
        path: String,
    },

    #[error("[{path}] unexpected HTTP status {}",
            status.map_or_else(|| "<none>".into(), |s| s.to_string()))]
    Http {
        path: String,
        status: Option<u16>,
        detail: Option<String>,
    },

    #[error("[{path}] request timed out after {timeout:?}")]
    Timeout { path: String, timeout: Duration },

    #[error("[{path}] connect failed: {source}")]
    Connect {
        path: String,
        source: reqwest::Error,
    },

    #[error("[{path}] failed to decode response (status {status}): {source}")]
    Decode {
        path: String,
        status: u16,
        source: serde_json::Error,
        snippet: String,
    },

    #[error("[{path}] server returned code=0 with null data")]
    EmptyData { path: String },

    #[error("[{path}] malformed response (missing numeric \"code\")")]
    MalformedResponse { path: String },
}

impl Error {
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

    /// 出错请求的路径。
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ErrorCode(pub i32);

impl ErrorCode {
    /// `0` 成功
    pub const OK: Self = Self(0);
    /// `1001` 缺少必填参数
    pub const MISSING_PARAM: Self = Self(1001);
    /// `1002` 参数格式错误
    pub const INVALID_PARAM_FORMAT: Self = Self(1002);
    /// `1003` 参数取值越界。
    pub const PARAM_OUT_OF_RANGE: Self = Self(1003);
    /// `1004` 参数冲突（如财务三表同时传 `start/end` 与 `limit`；
    /// 或基金 `thscode` 后缀与 `fund_type` 分区不一致）
    pub const PARAM_CONFLICT: Self = Self(1004);
    /// `2001` 未认证：`X-api-key` 缺失或无效
    pub const UNAUTHENTICATED: Self = Self(2001);
    /// `2003` 权限不足：API Key 无权调用该 capability
    pub const FORBIDDEN: Self = Self(2003);
    /// `3001` 标的不存在。
    pub const TICKER_NOT_FOUND: Self = Self(3001);
    /// `3002` 数据未就绪。
    pub const DATA_NOT_READY: Self = Self(3002);
    /// `3004` 标的类型不支持该能力（如用非 ETF 调用基金行情接口）
    pub const UNSUPPORTED_CAPABILITY: Self = Self(3004);
    /// `4001` 频率超限
    pub const RATE_LIMITED: Self = Self(4001);
    /// `5001` 服务内部错误
    pub const INTERNAL_ERROR: Self = Self(5001);
    /// `5002` 上游服务超时
    pub const UPSTREAM_TIMEOUT: Self = Self(5002);
    /// `5003` 数据源不可用
    pub const UPSTREAM_UNAVAILABLE: Self = Self(5003);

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
