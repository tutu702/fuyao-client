use crate::error::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ThsCode(Box<str>);

impl ThsCode {
    pub fn new(code: impl AsRef<str>) -> Result<Self, Error> {
        let raw = code.as_ref();
        if raw.is_empty() {
            return Err(Error::invalid("ThsCode", "must not be empty"));
        }
        if raw.contains(',') {
            return Err(Error::invalid(
                "ThsCode",
                "must contain exactly one code without commas; use CodeList for multiples",
            ));
        }
        if raw.chars().any(char::is_whitespace) {
            return Err(Error::invalid("ThsCode", "must not contain whitespace"));
        }
        Ok(Self(raw.to_owned().into_boxed_str()))
    }

    pub(crate) fn from_upstream(raw: String) -> Self {
        Self(raw.into_boxed_str())
    }
}

impl std::fmt::Display for ThsCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for ThsCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        String::deserialize(deserializer).map(Self::from_upstream)
    }
}

impl serde::Serialize for ThsCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl crate::http_client::QueryValue for ThsCode {
    fn to_query_string(&self) -> String {
        self.0.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodeList(Vec<ThsCode>);

impl CodeList {
    #[must_use]
    pub fn single(code: ThsCode) -> Self {
        Self(vec![code])
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &ThsCode> {
        self.0.iter()
    }

    #[must_use]
    pub fn as_joined(&self) -> String {
        self.0
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl From<ThsCode> for CodeList {
    fn from(code: ThsCode) -> Self {
        Self::single(code)
    }
}

impl From<Vec<ThsCode>> for CodeList {
    fn from(v: Vec<ThsCode>) -> Self {
        Self(v)
    }
}

impl crate::http_client::QueryValue for CodeList {
    fn to_query_string(&self) -> String {
        self.as_joined()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneOrMany<T>(Vec<T>);

impl<T> OneOrMany<T> {
    /// 单个取值，批量场景用 `From<Vec<T>>`
    #[must_use]
    pub fn one(value: T) -> Self {
        Self(vec![value])
    }
}

impl<T> From<Vec<T>> for OneOrMany<T> {
    fn from(values: Vec<T>) -> Self {
        Self(values)
    }
}

impl<T: crate::http_client::QueryValue> crate::http_client::QueryValue for OneOrMany<T> {
    fn to_query_string(&self) -> String {
        self.0
            .iter()
            .map(crate::http_client::QueryValue::to_query_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimestampMs(i64);

impl crate::http_client::QueryValue for TimestampMs {
    fn to_query_string(&self) -> String {
        self.0.to_string()
    }
}

impl serde::Serialize for TimestampMs {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> serde::Deserialize<'de> for TimestampMs {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct V;
        impl serde::de::Visitor<'_> for V {
            type Value = TimestampMs;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an integer or float millisecond timestamp")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(TimestampMs(v))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                i64::try_from(v)
                    .map(TimestampMs)
                    .map_err(serde::de::Error::custom)
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Self::Value, E> {
                let ms = if v.is_finite() {
                    v.round().clamp(i64::MIN as f64, i64::MAX as f64)
                } else {
                    0.0
                };
                Ok(TimestampMs(ms as i64))
            }
        }
        deserializer.deserialize_any(V)
    }
}

pub mod lenient_enum {
    use serde::Deserialize;
    /// # Errors
    ///
    /// 仅当输入不是合法的 JSON 时才报错；无法识别的枚举值会被静默降级为 `None`
    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
    where
        T: serde::de::DeserializeOwned,
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        if value.is_null() {
            return Ok(None);
        }
        Ok(serde_json::from_value(value).ok())
    }

    /// 序列化时按 `T` 自身的 `Serialize` 输出；`None` 跳过由字段上的
    /// `skip_serializing_if` 负责
    ///
    /// # Errors
    ///
    /// 委托给 `T` 的序列化实现
    pub fn serialize<S, T>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: serde::Serialize,
        S: serde::Serializer,
    {
        match value {
            Some(v) => v.serialize(serializer),
            None => serializer.serialize_none(),
        }
    }
}

pub mod lenient_int {
    use serde::Deserialize;

    pub fn number<'de, D, T>(deserializer: D) -> Result<T, D::Error>
    where
        T: serde::de::DeserializeOwned + Default,
        D: serde::Deserializer<'de>,
    {
        Ok(optional(deserializer)?.unwrap_or_default())
    }

    pub fn optional<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
    where
        T: serde::de::DeserializeOwned,
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let coerced = match &value {
            serde_json::Value::Null => return Ok(None),
            n if n.is_i64() || n.is_u64() => value,
            #[allow(clippy::cast_possible_truncation)]
            n @ serde_json::Value::Number(_) => {
                let Some(f) = n.as_f64() else { return Ok(None) };
                if !f.is_finite() {
                    return Ok(None);
                }
                serde_json::Value::from(f.round() as i64)
            }
            serde_json::Value::String(raw) => match raw.trim().parse::<f64>() {
                #[allow(clippy::cast_possible_truncation)]
                Ok(f) if f.is_finite() => serde_json::Value::from(f.round() as i64),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        Ok(serde_json::from_value(coerced).ok())
    }
}
