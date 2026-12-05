use std::borrow::Cow;

#[derive(Debug, Clone, Default)]
pub(crate) struct QueryPairs(Vec<(Cow<'static, str>, String)>);

impl QueryPairs {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn push<V: QueryValue + ?Sized>(
        &mut self,
        key: &'static str,
        value: &V,
    ) -> &mut Self {
        self.0.push((Cow::Borrowed(key), value.to_query_string()));
        self
    }

    pub(crate) fn push_opt<V: QueryValue>(
        &mut self,
        key: &'static str,
        value: Option<V>,
    ) -> &mut Self {
        if let Some(v) = value {
            self.push(key, &v);
        }
        self
    }

    pub(crate) fn push_opt_ref<V: QueryValue + ?Sized>(
        &mut self,
        key: &'static str,
        value: Option<&V>,
    ) -> &mut Self {
        if let Some(v) = value {
            self.push(key, v);
        }
        self
    }

    pub(crate) fn push_owned(&mut self, key: &str, value: &str) -> &mut Self {
        self.0.push((Cow::Owned(key.to_owned()), value.to_owned()));
        self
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

pub(crate) trait QueryValue {
    fn to_query_string(&self) -> String;
}

fn percent_encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

macro_rules! impl_query_display {
    ($($t:ty),+$(,)?) => {
        $(
            impl QueryValue for $t {
                fn to_query_string(&self) -> String {
                    self.to_string()
                }
            }
        )+
    };
}

impl_query_display!(
    i64,
    i32,
    u64,
    u32,
    u16,
    u8,
    usize,
    f64,
    bool,
    String,
    std::num::NonZeroU32,
    std::num::NonZeroU8,
);

impl QueryValue for str {
    fn to_query_string(&self) -> String {
        self.to_owned()
    }
}

impl QueryValue for &str {
    fn to_query_string(&self) -> String {
        (*self).to_owned()
    }
}

impl<T: QueryValue> QueryValue for &T {
    fn to_query_string(&self) -> String {
        (*self).to_query_string()
    }
}
