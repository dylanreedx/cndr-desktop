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
        let entry = match self.store.get(key) {
            Some(e) => e,
            None => {
                self.misses.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        };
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    // A complex struct used to test generic set/get roundtrips
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestRecord {
        id: u32,
        name: String,
        tags: Vec<String>,
        score: f64,
    }

    // ---- Construction ----

    #[test]
    fn new_cache_is_empty() {
        let cache = QueryCache::new();
        let stats = cache.stats();
        assert_eq!(stats.size, 0);
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 0);
        assert_eq!(stats.hit_rate, 0.0);
        // Internal store should also be empty
        assert_eq!(cache.store.len(), 0);
    }

    #[test]
    fn default_equals_new() {
        let a = QueryCache::new();
        let b = QueryCache::default();
        let sa = a.stats();
        let sb = b.stats();
        assert_eq!(sa.size, sb.size);
        assert_eq!(sa.hits, sb.hits);
        assert_eq!(sa.misses, sb.misses);
        assert_eq!(sa.hit_rate, sb.hit_rate);
        assert_eq!(a.store.len(), b.store.len());
    }

    // ---- get/set ----

    #[test]
    fn set_and_get_string() {
        let cache = QueryCache::new();
        cache.set("key1", "hello world".to_string(), 60_000, vec![]);
        let result: Option<String> = cache.get("key1");
        assert_eq!(result, Some("hello world".to_string()));
    }

    #[test]
    fn set_and_get_struct() {
        let cache = QueryCache::new();
        let record = TestRecord {
            id: 42,
            name: "test".to_string(),
            tags: vec!["rust".to_string(), "cache".to_string()],
            score: 9.5,
        };
        cache.set("record_key", record.clone(), 60_000, vec![]);
        let result: Option<TestRecord> = cache.get("record_key");
        assert_eq!(result, Some(record));
    }

    #[test]
    fn get_missing_key_returns_none() {
        let cache = QueryCache::new();
        let result: Option<String> = cache.get("nonexistent");
        assert!(result.is_none());
    }

    #[test]
    fn get_increments_miss_on_absent() {
        let cache = QueryCache::new();
        let _: Option<String> = cache.get("no_such_key");
        let stats = cache.stats();
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hits, 0);
    }

    #[test]
    fn get_increments_hit_on_present() {
        let cache = QueryCache::new();
        cache.set("k", 42_i32, 60_000, vec![]);
        let _: Option<i32> = cache.get("k");
        let stats = cache.stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 0);
    }

    #[test]
    fn overwrite_key_does_not_double_size() {
        let cache = QueryCache::new();
        cache.set("dup", "first".to_string(), 60_000, vec![]);
        cache.set("dup", "second".to_string(), 60_000, vec![]);
        let stats = cache.stats();
        assert_eq!(stats.size, 1);
        // Value should be the latest one
        let result: Option<String> = cache.get("dup");
        assert_eq!(result, Some("second".to_string()));
    }

    // ---- TTL ----

    #[test]
    fn expired_entry_returns_none() {
        let cache = QueryCache::new();
        // ttl_ms = 0 means the entry expires immediately (now - timestamp >= 0 is always true)
        cache.set("ttl_zero", "value".to_string(), 0, vec![]);
        let result: Option<String> = cache.get("ttl_zero");
        assert!(result.is_none());
    }

    #[test]
    fn non_expired_entry_is_returned() {
        let cache = QueryCache::new();
        // Use a very large TTL to ensure it does not expire during the test
        cache.set("long_ttl", "still_here".to_string(), 3_600_000, vec![]);
        let result: Option<String> = cache.get("long_ttl");
        assert_eq!(result, Some("still_here".to_string()));
    }

    #[test]
    fn expired_entry_increments_miss() {
        let cache = QueryCache::new();
        cache.set("expired_key", "v".to_string(), 0, vec![]);
        let _: Option<String> = cache.get("expired_key");
        let stats = cache.stats();
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hits, 0);
    }

    // ---- invalidate ----

    #[test]
    fn invalidate_existing_returns_true() {
        let cache = QueryCache::new();
        cache.set("to_remove", "data".to_string(), 60_000, vec![]);
        let removed = cache.invalidate("to_remove");
        assert!(removed);
        // Entry should be gone
        let result: Option<String> = cache.get("to_remove");
        assert!(result.is_none());
    }

    #[test]
    fn invalidate_absent_returns_false() {
        let cache = QueryCache::new();
        let removed = cache.invalidate("ghost");
        assert!(!removed);
    }

    #[test]
    fn get_after_invalidate_returns_none() {
        let cache = QueryCache::new();
        cache.set("temp", 99_i32, 60_000, vec![]);
        cache.invalidate("temp");
        let result: Option<i32> = cache.get("temp");
        assert!(result.is_none());
    }

    // ---- invalidate_by_source ----

    #[test]
    fn removes_matching_entries() {
        let cache = QueryCache::new();
        cache.set("w1", "a".to_string(), 60_000, vec!["work".to_string()]);
        cache.set("w2", "b".to_string(), 60_000, vec!["work".to_string()]);
        cache.set("l1", "c".to_string(), 60_000, vec!["local".to_string()]);

        let removed = cache.invalidate_by_source("work");
        assert_eq!(removed, 2);

        // Work entries are gone
        let r1: Option<String> = cache.get("w1");
        let r2: Option<String> = cache.get("w2");
        assert!(r1.is_none());
        assert!(r2.is_none());

        // Local entry survives
        let r3: Option<String> = cache.get("l1");
        assert_eq!(r3, Some("c".to_string()));
    }

    #[test]
    fn multiple_sources_per_entry() {
        let cache = QueryCache::new();
        // Entry tagged with both "work" and "local"
        cache.set(
            "multi",
            "val".to_string(),
            60_000,
            vec!["work".to_string(), "local".to_string()],
        );

        let removed = cache.invalidate_by_source("work");
        assert_eq!(removed, 1);

        let result: Option<String> = cache.get("multi");
        assert!(result.is_none());
    }

    #[test]
    fn no_matches_returns_zero() {
        let cache = QueryCache::new();
        cache.set("k1", "v".to_string(), 60_000, vec!["local".to_string()]);

        let removed = cache.invalidate_by_source("nonexistent_source");
        assert_eq!(removed, 0);

        // Original entry still present
        let result: Option<String> = cache.get("k1");
        assert_eq!(result, Some("v".to_string()));
    }

    #[test]
    fn empty_cache_returns_zero() {
        let cache = QueryCache::new();
        let removed = cache.invalidate_by_source("any");
        assert_eq!(removed, 0);
    }

    #[test]
    fn size_accurate_after_invalidate() {
        let cache = QueryCache::new();
        cache.set("a", 1_i32, 60_000, vec!["src".to_string()]);
        cache.set("b", 2_i32, 60_000, vec!["src".to_string()]);
        cache.set("c", 3_i32, 60_000, vec!["other".to_string()]);

        assert_eq!(cache.stats().size, 3);

        cache.invalidate_by_source("src");

        assert_eq!(cache.stats().size, 1);
    }

    // ---- stats ----

    #[test]
    fn hit_rate_zero_no_accesses() {
        let cache = QueryCache::new();
        let stats = cache.stats();
        assert_eq!(stats.hit_rate, 0.0);
    }

    #[test]
    fn hit_rate_correct_after_mixed() {
        let cache = QueryCache::new();
        cache.set("present", "v".to_string(), 60_000, vec![]);

        // 2 hits
        let _: Option<String> = cache.get("present");
        let _: Option<String> = cache.get("present");
        // 1 miss
        let _: Option<String> = cache.get("absent");

        let stats = cache.stats();
        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 1);
        // hit_rate = 2/3
        let expected = 2.0_f64 / 3.0_f64;
        assert!((stats.hit_rate - expected).abs() < 1e-10);
    }

    #[test]
    fn no_division_by_zero() {
        // Fresh cache: total = 0, hit_rate should not panic and should be 0.0
        let cache = QueryCache::new();
        let stats = cache.stats();
        assert_eq!(stats.hit_rate, 0.0);
        assert!(stats.hit_rate.is_finite());
    }

    // ---- clear ----

    #[test]
    fn clear_empties_and_resets() {
        let cache = QueryCache::new();
        cache.set("x", "data".to_string(), 60_000, vec![]);
        cache.set("y", "more".to_string(), 60_000, vec![]);
        let _: Option<String> = cache.get("x");
        let _: Option<String> = cache.get("missing");

        // Confirm state before clear
        let before = cache.stats();
        assert_eq!(before.size, 2);
        assert!(before.hits > 0 || before.misses > 0);

        cache.clear();

        let stats = cache.stats();
        assert_eq!(stats.size, 0);
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 0);
        assert_eq!(stats.hit_rate, 0.0);
        assert_eq!(cache.store.len(), 0);

        // get after clear returns None
        let result: Option<String> = cache.get("x");
        assert!(result.is_none());
    }
}
