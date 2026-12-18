pub(crate) mod client;
pub(crate) mod query;
pub(crate) mod rate;
pub(crate) mod response;

pub(crate) use query::{QueryPairs, QueryValue};

/// Official service base URL.
pub(crate) const DEFAULT_BASE_URL: &str = "https://fuyao.aicubes.cn";

pub(crate) const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

pub(crate) const DECODE_SNIPPET_CHARS: usize = 256;

pub(crate) fn snippet_of(body: &str) -> String {
    if body.chars().count() <= DECODE_SNIPPET_CHARS {
        return body.to_owned();
    }

    let mut out: String = body.chars().take(DECODE_SNIPPET_CHARS).collect();
    out.push('_');
    out
}
