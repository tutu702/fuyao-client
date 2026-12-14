use crate::http_client::QueryValue;
use crate::types::ItemList;

/// 同花顺指数分类标签
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ThsIndexTag {
    /// 同花顺概念板块（`cn_concept`）
    #[default]
    CnConcept,
    /// 地域板块（`region`）
    Region,
    /// 特色指数（`tszs`）
    Tszs,
    /// 行业指数（`industry`）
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

/// 同花顺指数清单条目
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThsIndexListItem {
    /// 指数完整代码，如 `886042.TI`
    pub thscode: crate::ThsCode,
    /// 指数名称
    pub name: String,
}

/// 指数成分股条目
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IndexConstituentItem {
    /// 成分股完整代码
    pub thscode: crate::ThsCode,
    /// 纯代码（无后缀）
    pub ticker: String,
    /// 名称
    pub name: String,
}

pub type IndexListData<T> = ItemList<T>;
