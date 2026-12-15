use std::str::FromStr;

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
    pub fn len(&self) -> usize {
        self.0.len()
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
    /// A single value; use `From<Vec<T>>` for multiple values.
    #[must_use]
    pub fn one(value: T) -> Self {
        Self(vec![value])
    }

    /// A list of values.
    #[must_use]
    pub fn many(values: impl IntoIterator<Item = T>) -> Self {
        Self(values.into_iter().collect())
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the collection is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Iterate by reference, avoiding clones.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter()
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

impl TimestampMs {
    /// The current time.
    #[must_use]
    pub fn now() -> Self {
        Self(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                // u128 → i64：先经 u64 收敛，超界时钳位而非截断。
                .map_or(0, |d| {
                    u64::try_from(d.as_millis())
                        .and_then(i64::try_from)
                        .unwrap_or(i64::MAX)
                }),
        )
    }

    /// Construct directly from a millisecond count.
    #[must_use]
    pub const fn from_millis(ms: i64) -> Self {
        Self(ms)
    }

    /// The raw millisecond value.
    #[must_use]
    pub const fn as_millis(self) -> i64 {
        self.0
    }
}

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

impl std::fmt::Display for TimestampMs {
    /// ISO-8601 in UTC. No `chrono` dependency: uses the days-from-civil algorithm (Howard Hinnant).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let secs = self.0.div_euclid(1000);
        let millis = self.0.rem_euclid(1000);
        let days = secs.div_euclid(86_400);
        let tod = secs.rem_euclid(86_400);
        let (y, m, d) = civil_from_days(days);
        write!(
            f,
            "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}",
            tod / 3600,
            (tod % 3600) / 60,
            tod % 60
        )?;
        if millis != 0 {
            write!(f, ".{millis:03}")?;
        }
        f.write_str("Z")
    }
}

const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    // MSRV 1.85 下 `i64::from(bool)` 尚非 const，故显式分支。
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

/// Milliseconds by which the Shanghai time zone (UTC+8, no daylight saving) leads UTC.
const SHANGHAI_OFFSET_MS: i64 = 8 * 3_600 * 1_000;
const DAY_MS: i64 = 86_400 * 1_000;

/// Financial report period in `yyyy-N` form.
///
/// `N` is an **enum**, not a free-form number: upstream only accepts 1–4
/// (`1` = Q1 report, `2` = interim report, `3` = Q3 report, `4` = annual report),
/// and a value like `2025-5` is rejected with `code=1002`. Modeling the period as
/// a type makes such mistakes impossible to construct.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReportPeriod {
    year: u16,
    quarter: Quarter,
}

/// Quarter within a report period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Quarter {
    /// Q1 report (`1`)
    Q1 = 1,
    /// Interim (half-year) report (`2`)
    Q2 = 2,
    /// Q3 report (`3`)
    Q3 = 3,
    /// Annual report (`4`)
    Q4 = 4,
}

impl Quarter {
    #[must_use]
    pub const fn as_num(self) -> u8 {
        self as u8
    }
}

impl std::fmt::Display for Quarter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_num())
    }
}

impl serde::Serialize for Quarter {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.as_num().to_string())
    }
}

impl<'de> serde::Deserialize<'de> for Quarter {
    /// Lenient: accepts both `1` and `"1"`; unrecognized values are carried as `None` by the field's `Option`.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let v = serde_json::Value::deserialize(deserializer)?;
        let n = match &v {
            serde_json::Value::Number(x) => x.as_i64().and_then(|x| u8::try_from(x).ok()),
            serde_json::Value::String(s) => s.trim().parse::<u8>().ok(),
            _ => None,
        };
        match n {
            Some(1) => Ok(Self::Q1),
            Some(2) => Ok(Self::Q2),
            Some(3) => Ok(Self::Q3),
            Some(4) => Ok(Self::Q4),
            _ => Err(serde::de::Error::custom("quarter must be 1..=4")),
        }
    }
}

impl ReportPeriod {
    #[must_use]
    pub const fn new(year: u16, quarter: Quarter) -> Self {
        Self { year, quarter }
    }

    /// Parses a `yyyy-N` string.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let bad = || Error::invalid("ReportPeriod", r#"must match yyyy-[1..4] (e.g. "2025-1")"#);
        let (y, q) = s.split_once('-').ok_or_else(bad)?;
        if y.len() != 4 {
            return Err(bad());
        }
        let year = y.parse::<u16>().map_err(|_| bad())?;
        let quarter = match q {
            "1" => Quarter::Q1,
            "2" => Quarter::Q2,
            "3" => Quarter::Q3,
            "4" => Quarter::Q4,
            _ => return Err(bad()),
        };
        Ok(Self { year, quarter })
    }

    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    #[must_use]
    pub const fn quarter(self) -> Quarter {
        self.quarter
    }
}

impl std::fmt::Display for ReportPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{}", self.year, self.quarter.as_num())
    }
}

impl FromStr for ReportPeriod {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl serde::Serialize for ReportPeriod {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

impl crate::http_client::QueryValue for ReportPeriod {
    fn to_query_string(&self) -> String {
        self.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReportLimit(u8);

impl ReportLimit {
    /// Upstream default number of periods (used when `limit` is omitted)
    pub const DEFAULT: u8 = 4;
    /// Upper bound.
    pub const MAX: u8 = 20;

    pub fn new(n: u8) -> Result<Self, Error> {
        if n == 0 || n > Self::MAX {
            return Err(Error::invalid(
                "ReportLimit",
                format!("limit must be within [1, {}]", Self::MAX),
            ));
        }
        Ok(Self(n))
    }

    /// The number of periods.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl crate::http_client::QueryValue for ReportLimit {
    fn to_query_string(&self) -> String {
        self.0.to_string()
    }
}

/// Page size for the limit-up/limit-down pools; construction validates `[1, 200]`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolSize(u16);

impl PoolSize {
    /// Upper bound
    pub const MAX: u16 = 200;

    pub fn new(n: u16) -> Result<Self, Error> {
        if n == 0 || n > Self::MAX {
            return Err(Error::invalid(
                "PoolSize",
                format!("size must be within [1, {}]", Self::MAX),
            ));
        }
        Ok(Self(n))
    }

    /// The page size value.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

impl crate::http_client::QueryValue for PoolSize {
    fn to_query_string(&self) -> String {
        self.0.to_string()
    }
}

pub mod lenient_enum {
    use serde::Deserialize;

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

    /// Serializes using `T`'s own `Serialize` implementation; skipping `None`
    /// is handled by `skip_serializing_if` on the field
    ///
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateStr {
    year: u16,
    month: u8,
    day: u8,
}

impl DateStr {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, Error> {
        if !(1..=12).contains(&month) {
            return Err(Error::invalid("DateStr", "month must be within 1..=12"));
        }

        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(Error::invalid(
                "DateStr",
                format!("day must be within 1..={max_day} for {year}-{month:02}"),
            ));
        }

        Ok(Self { year, month, day })
    }

    /// Millisecond timestamp for midnight of this calendar day in **Asia/Shanghai**
    ///
    /// ```
    /// use fuyao_client::DateStr;
    ///
    /// let ms = DateStr::new(2025, 1, 1)?.at_shanghai_midnight();
    /// assert_eq!(ms.as_millis(), 1_735_660_800_000);
    /// # Ok::<(), fuyao_client::Error>(())
    /// ```
    #[must_use]
    pub const fn at_shanghai_midnight(self) -> TimestampMs {
        let days = days_from_civil(self.year as i64, self.month as i64, self.day as i64);
        // 上海零点 = 该日 UTC 零点减去 8 小时。
        TimestampMs::from_millis(days * DAY_MS - SHANGHAI_OFFSET_MS)
    }
}

impl std::fmt::Display for DateStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl crate::http_client::QueryValue for DateStr {
    fn to_query_string(&self) -> String {
        self.to_string()
    }
}

impl serde::Serialize for DateStr {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[must_use]
fn is_leap(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[must_use]
fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}
