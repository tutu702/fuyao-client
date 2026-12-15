use crate::http_client::QueryValue;
use crate::types::ItemList;

/// Category tag for THS (Tonghuashun) indices.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ThsIndexTag {
    /// THS concept sector (`cn_concept`).
    #[default]
    CnConcept,
    /// Regional sector (`region`).
    Region,
    /// Featured index (`tszs`).
    Tszs,
    /// Industry index (`industry`).
    Industry,
}

impl ThsIndexTag {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CnConcept => "cn_concept",
            Self::Region => "region",
            Self::Tszs => "tszs",
            Self::Industry => "industry",
        }
    }
}

impl std::fmt::Display for ThsIndexTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl QueryValue for ThsIndexTag {
    fn to_query_string(&self) -> String {
        (*self).as_str().to_owned()
    }
}

/// Entry in a THS index list.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThsIndexListItem {
    /// Full index code, e.g. `886042.TI`.
    pub thscode: crate::ThsCode,
    /// Index name.
    pub name: String,
}

/// Entry in an index constituent list.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IndexConstituentItem {
    /// Full code of the constituent stock.
    pub thscode: crate::ThsCode,
    /// Bare code (no exchange suffix).
    pub ticker: String,
    /// Name.
    pub name: String,
}

pub type IndexListData<T> = ItemList<T>;
