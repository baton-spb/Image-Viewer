use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

/// Statistics snapshot for diagnostics and Inspector/Settings display.
#[derive(Debug, Clone, Copy, Default)]
pub struct CacheStats {
    pub entries: usize,
    pub used_bytes: usize,
    pub max_bytes: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

/// Byte-budgeted LRU cache used for both L2 (Decoded RAM) and L3 (Thumbnail) tiers.
/// Guarantees bounded memory footprint with explicit eviction of least-recently-used entries.
pub struct LruByteCache<K, V> {
    max_bytes: usize,
    used_bytes: usize,
    entries: HashMap<K, (V, usize)>,
    order: VecDeque<K>,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl<K, V> LruByteCache<K, V>
where
    K: Eq + Hash + Clone,
{
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes: max_bytes.max(1),
            used_bytes: 0,
            entries: HashMap::new(),
            order: VecDeque::new(),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    pub fn set_max_bytes(&mut self, max_bytes: usize) {
        self.max_bytes = max_bytes.max(1);
        self.evict_to_budget(None);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if self.entries.contains_key(key) {
            self.hits += 1;
            self.touch(key);
            self.entries.get(key).map(|(v, _)| v)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    /// Inserts an item with its estimated byte cost and evicts oldest entries until
    /// within budget. Always keeps the newly inserted item even if it exceeds `max_bytes`
    /// on its own (so a single 100 MP image can still be displayed cleanly).
    pub fn insert(&mut self, key: K, value: V, bytes: usize) {
        if let Some((_, old_bytes)) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old_bytes);
            self.remove_from_order(&key);
        }

        self.entries.insert(key.clone(), (value, bytes));
        self.order.push_back(key.clone());
        self.used_bytes = self.used_bytes.saturating_add(bytes);
        self.evict_to_budget(Some(&key));
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (val, bytes) = self.entries.remove(key)?;
        self.used_bytes = self.used_bytes.saturating_sub(bytes);
        self.remove_from_order(key);
        Some(val)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.used_bytes = 0;
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.entries.len(),
            used_bytes: self.used_bytes,
            max_bytes: self.max_bytes,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }

    fn touch(&mut self, key: &K) {
        self.remove_from_order(key);
        self.order.push_back(key.clone());
    }

    fn remove_from_order(&mut self, key: &K) {
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            self.order.remove(pos);
        }
    }

    fn evict_to_budget(&mut self, protected: Option<&K>) {
        while self.used_bytes > self.max_bytes && self.entries.len() > 1 {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if protected.is_some_and(|p| p == &oldest) {
                self.order.push_back(oldest);
                if self.entries.len() <= 1 {
                    break;
                }
                continue;
            }
            if let Some((_, bytes)) = self.entries.remove(&oldest) {
                self.used_bytes = self.used_bytes.saturating_sub(bytes);
                self.evictions += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru_evicts_least_recently_used_respecting_byte_budget() {
        let mut cache = LruByteCache::new(100);
        cache.insert("a", vec![1u8; 40], 40);
        cache.insert("b", vec![2u8; 40], 40);
        // Touch "a" so "b" becomes LRU.
        assert!(cache.get(&"a").is_some());
        cache.insert("c", vec![3u8; 40], 40);

        assert!(cache.contains(&"a"));
        assert!(!cache.contains(&"b"));
        assert!(cache.contains(&"c"));
        assert_eq!(cache.stats().used_bytes, 80);
        assert_eq!(cache.stats().evictions, 1);
    }

    #[test]
    fn oversized_single_item_is_still_retained() {
        let mut cache = LruByteCache::new(50);
        cache.insert("small", vec![0u8; 20], 20);
        cache.insert("huge", vec![0u8; 200], 200);
        assert!(!cache.contains(&"small"));
        assert!(cache.contains(&"huge"));
    }

    #[test]
    fn shrinking_budget_evicts_immediately() {
        let mut cache = LruByteCache::new(200);
        cache.insert(1, 10, 60);
        cache.insert(2, 20, 60);
        cache.insert(3, 30, 60);
        cache.set_max_bytes(100);
        assert_eq!(cache.stats().entries, 1);
        assert!(cache.contains(&3));
    }
}
