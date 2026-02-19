use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use dashmap::DashMap;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub use conductor_core::{CacheEntry, CacheStats};

pub struct QueryCache {
    store: DashMap<String, CacheEntry<serde_json::Value>>,
    hits: AtomicU64,
    misses: AtomicU64,
    size: AtomicU64,
}

impl QueryCache {
    pub fn new() -> Self {
        Self {
            store: DashMap::new(),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            size: AtomicU64::new(0),
        }
    }

    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let entry = self.store.get(key)?;
        let now = now_ms();

        // Check TTL expiry
        if now - entry.timestamp >= entry.ttl {
            drop(entry);
            self.store.remove(key);
            self.size.fetch_sub(1, Ordering::Relaxed);
            self.misses.fetch_add(1, Ordering::Relaxed);
            return None;
        }

        // Deserialize
        match serde_json::from_value::<T>(entry.data.clone()) {
            Ok(value) => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                Some(value)
            }
            Err(_) => {
                drop(entry);
                self.store.remove(key);
                self.size.fetch_sub(1, Ordering::Relaxed);
                self.misses.fetch_add(1, Ordering::Relaxed);
                None
            }
        }
    }

    pub fn set<T: Serialize>(&self, key: &str, value: T, ttl_ms: i64, invalidated_by: Vec<String>) {
        let data = match serde_json::to_value(&value) {
            Ok(v) => v,
            Err(_) => return,
        };

        let is_new = !self.store.contains_key(key);
        self.store.insert(
            key.to_string(),
            CacheEntry {
                data,
                timestamp: now_ms(),
                ttl: ttl_ms,
                invalidated_by,
            },
        );

        if is_new {
            self.size.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn invalidate(&self, key: &str) -> bool {
        let removed = self.store.remove(key).is_some();
        if removed {
            self.size.fetch_sub(1, Ordering::Relaxed);
        }
        removed
    }

    pub fn invalidate_by_source(&self, source: &str) -> usize {
        let before = self.store.len();
        self.store.retain(|_, entry| !entry.invalidated_by.iter().any(|s| s == source));
        let removed = before - self.store.len();
        self.size.fetch_sub(removed as u64, Ordering::Relaxed);
        removed
    }

    pub fn stats(&self) -> CacheStats {
        let hits = self.hits.load(Ordering::Relaxed);
        let misses = self.misses.load(Ordering::Relaxed);
        let size = self.size.load(Ordering::Relaxed);
        let total = hits + misses;
        let hit_rate = if total == 0 { 0.0 } else { hits as f64 / total as f64 };
        CacheStats {
            size: size as i64,
            hits: hits as i64,
            misses: misses as i64,
            hit_rate,
        }
    }

    pub fn clear(&self) {
        self.store.clear();
        self.hits.store(0, Ordering::Relaxed);
        self.misses.store(0, Ordering::Relaxed);
        self.size.store(0, Ordering::Relaxed);
    }
}

impl Default for QueryCache {
    fn default() -> Self {
        Self::new()
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
