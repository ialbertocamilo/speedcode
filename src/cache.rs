use std::collections::{HashMap, VecDeque};
/// A simple Least‑Recently‑Used (LRU) cache.
///
/// The cache stores key/value pairs of type `String`.  When the cache
/// reaches its capacity, inserting a new entry evicts the least
/// recently used one.
///
/// Internally it keeps a `HashMap` for O(1) key lookup and a
/// `VecDeque` that records the usage order.  The most recently
/// accessed key is stored at the front of the deque, while the
/// least recently used key is at the back.
pub struct LRUCache {
    capacity: usize,
    map: HashMap<String, String>,
    order: VecDeque<String>,
}

impl LRUCache {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "LRUCache capacity must be > 0");
        LRUCache {
            capacity,
            map: HashMap::with_capacity(capacity),
            order: VecDeque::with_capacity(capacity),
        }
    }

    pub fn get(&mut self, key: &String) -> Option<&String> {
        self.move_to_front(key.clone());
        self.map.get(key)
    }
    pub fn put(&mut self, key: String, value: String) {
        if self.map.contains_key(&key) {
            self.map.insert(key.clone(), value);
            self.move_to_front(key);
        } else {
            if self.map.len() == self.capacity {
                if let Some(lru_key) = self.order.pop_back() {
                    self.map.remove(&lru_key);
                }
            }
            self.map.insert(key.clone(), value);
            self.order.push_front(key);
        }
    }


    pub fn get_size(&self) -> usize {
        self.map.len()
    }

    fn move_to_front(&mut self, key: String) {
        if let Some(pos) = self.order.iter().position(|k| k == &key) {
            self.order.remove(pos);
        }
        self.order.push_front(key);
    }
}
