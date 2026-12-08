#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ItemList<T> {
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    #[serde(default = "Vec::new")]
    pub item: Vec<T>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PagedList<T> {
    #[serde(default)]
    pub timestamp: Option<crate::TimestampMs>,
    #[serde(default, deserialize_with = "crate::lenient_int::optional")]
    pub total: Option<u64>,
    #[serde(default = "Vec::new")]
    pub item: Vec<T>,
}
