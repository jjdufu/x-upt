//! Thread-safe replay nonce and Digest `nc` counter store with throttled O(1) TTL eviction.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

#[derive(Debug)]
struct NonceEntry {
    created: Instant,
    last_nc: u64,
}

#[derive(Debug)]
struct NonceInner {
    entries: HashMap<String, NonceEntry>,
    last_sweep: Instant,
}

/// Replay-protection nonce table isolated per protocol front.
#[derive(Debug)]
pub struct NonceStore {
    ttl: Duration,
    inner: Mutex<NonceInner>,
}

impl NonceStore {
    /// Creates a new [`NonceStore`] with the given retention `ttl_seconds`.
    #[must_use]
    pub fn new(ttl_seconds: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_seconds.max(1)),
            inner: Mutex::new(NonceInner {
                entries: HashMap::new(),
                last_sweep: Instant::now(),
            }),
        }
    }

    fn sweep_if_due(guard: &mut NonceInner, ttl: Duration) {
        if guard.last_sweep.elapsed() >= Duration::from_secs(5) {
            guard.entries.retain(|_, e| e.created.elapsed() < ttl);
            guard.last_sweep = Instant::now();
        }
    }

    /// Checks whether `nonce` currently exists and has not expired.
    #[must_use]
    pub fn contains(&self, nonce: &str) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        Self::sweep_if_due(&mut guard, self.ttl);
        guard
            .entries
            .get(nonce)
            .is_some_and(|e| e.created.elapsed() < self.ttl)
    }

    /// Inserts `nonce` if absent or expired; returns `false` when replayed within TTL.
    #[must_use]
    pub fn insert(&self, nonce: &str) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        Self::sweep_if_due(&mut guard, self.ttl);
        if let Some(existing) = guard.entries.get(nonce)
            && existing.created.elapsed() < self.ttl
        {
            return false;
        }
        guard.entries.insert(
            nonce.to_string(),
            NonceEntry {
                created: Instant::now(),
                last_nc: 0,
            },
        );
        true
    }

    /// Validates and advances RFC 7616 Digest `nc` strictly monotonically.
    #[must_use]
    pub fn accept_nc(&self, nonce: &str, nc: u64) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        Self::sweep_if_due(&mut guard, self.ttl);
        let ttl = self.ttl;
        let Some(entry) = guard.entries.get_mut(nonce) else {
            return false;
        };
        if entry.created.elapsed() >= ttl || nc <= entry.last_nc {
            return false;
        }
        entry.last_nc = nc;
        true
    }
}
