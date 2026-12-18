use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

#[derive(Debug)]
pub(crate) struct RateLimiter {
    interval: Duration,
    /// Send time of the previous request
    last: Mutex<Option<Instant>>,
}

impl RateLimiter {
    pub(crate) fn new(interval: Duration) -> Self {
        Self {
            interval,
            last: Mutex::new(None),
        }
    }

    #[must_use]
    pub(crate) fn interval(&self) -> Duration {
        self.interval
    }

    /// Acquire a send slot, waiting until the interval since the previous request elapses
    pub(crate) async fn acquire(&self) {
        if self.interval.is_zero() {
            return;
        }

        let mut guard = self.last.lock().await;
        let now = Instant::now();
        if let Some(prev) = *guard {
            // checked_sub: no wait needed if enough time has already passed
            if let Some(wait) = self.interval.checked_sub(now.duration_since(prev)) {
                tokio::time::sleep(wait).await;
            }
        }

        // send time is now fixed, refresh immediately; the guard drops here,
        // letting the next queued caller through
        *guard = Some(Instant::now());
    }
}
