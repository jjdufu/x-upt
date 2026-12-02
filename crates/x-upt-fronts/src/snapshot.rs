//! Lock-free-across-await runtime snapshot holder and hierarchical simulated random latency helpers.

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use rand::RngExt;
use x_upt_core::domain::{FrontName, GlobalSettings, LatencyPolicy};
use x_upt_store::dto::RuntimeSnapshotData;

/// Thread-safe handle to the current immutable [`RuntimeSnapshotData`].
///
/// Readers clone the inner [`Arc`] and release the lock immediately before any `.await`.
#[derive(Debug, Clone)]
pub struct SharedRuntime {
    inner: Arc<RwLock<Arc<RuntimeSnapshotData>>>,
}

impl SharedRuntime {
    /// Wraps an initial snapshot.
    #[must_use]
    pub fn new(initial: RuntimeSnapshotData) -> Self {
        Self {
            inner: Arc::new(RwLock::new(Arc::new(initial))),
        }
    }

    /// Loads a cheap [`Arc`] clone of the current runtime snapshot.
    #[must_use]
    pub fn load(&self) -> Arc<RuntimeSnapshotData> {
        let guard = self.inner.read().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(&guard)
    }

    /// Atomically swaps in a freshly rebuilt snapshot.
    pub fn store(&self, next: RuntimeSnapshotData) {
        let mut guard = self.inner.write().unwrap_or_else(PoisonError::into_inner);
        *guard = Arc::new(next);
    }
}

/// Sleeps for a random duration within `[min_ms, max_ms]` and returns elapsed ms.
pub async fn sleep_range_ms(min_ms: u64, max_ms: u64) -> u64 {
    let hi = max_ms.max(min_ms);
    if hi == 0 {
        return 0;
    }
    let ms = if min_ms == hi {
        min_ms
    } else {
        rand::rng().random_range(min_ms..=hi)
    };
    if ms > 0 {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }
    ms
}

/// Sleeps for a random duration within global `[latency_min_ms, latency_max_ms]` and returns elapsed ms.
pub async fn simulate_latency(settings: &GlobalSettings) -> u64 {
    sleep_range_ms(settings.latency_min_ms, settings.latency_max_ms).await
}

/// Resolves and sleeps according to `method` override -> `front` override -> `GlobalSettings`.
pub async fn simulate_for_method(
    snap: &RuntimeSnapshotData,
    front: FrontName,
    method: Option<&str>,
) -> u64 {
    let method_pol = method.and_then(|m| snap.dataset.method_latency(m));
    simulate_for_custom_latency(snap, front, method_pol).await
}

/// Resolves and sleeps according to `item_latency` override -> `front` override -> `GlobalSettings`.
pub async fn simulate_for_custom_latency(
    snap: &RuntimeSnapshotData,
    front: FrontName,
    item_latency: Option<LatencyPolicy>,
) -> u64 {
    if let Some(pol) = item_latency
        && pol.enabled
    {
        return sleep_range_ms(pol.min_ms, pol.max_ms).await;
    }
    if let Some(front_rec) = snap.fronts.get(&front)
        && front_rec.latency.enabled
    {
        return sleep_range_ms(front_rec.latency.min_ms, front_rec.latency.max_ms).await;
    }
    simulate_latency(&snap.settings).await
}
