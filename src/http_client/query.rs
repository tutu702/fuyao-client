use std::borrow::Cow;

#[derive(Debug, Clone, Default)]
pub(crate) struct QueryPairs(Vec<(Cow<'static, str>, String)>);

impl QueryPairs {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn encode(&self) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        let mut out = String::new();
        for (key, value) in &self.0 {
            if !out.is_empty() {
                out.push('&');
            }
            out.push_str(&percent_encode(key));
            out.push('=');
            out.push_str(&percent_encode(value));
        }
        Some(out)
    }
}

fn percent_encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
