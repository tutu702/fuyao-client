mod prices;

pub use prices::{PricesResource, SnapshotParams};

use std::sync::Arc;

use crate::http_client::client::HttpClient;

#[derive(Debug, Clone)]
pub struct AShareDomain {
    http: Arc<HttpClient>,
}

impl AShareDomain {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// 行情：快照与历史 K 线。
    #[must_use]
    pub fn prices(&self) -> PricesResource {
        PricesResource::new(Arc::clone(&self.http))
    }
}
