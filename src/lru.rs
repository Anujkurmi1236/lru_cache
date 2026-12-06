use std::collections::HashMap;
use std::hash::Hash;

use crate::node::Node;

pub struct LRUCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Option<Node<K, V>>>,
    head: Option<usize>,
    tail: Option<usize>,
    free_list: Vec<usize>,
}

impl<K: Eq + Hash + Clone, V> LRUCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LRUCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::with_capacity(capacity),
            head: None,
            tail: None,
            free_list: Vec::new(),
        }
    }

    pub fn allocate(&mut self, node: Node<K, V>) -> usize {
        if let Some(index) = self.free_list.pop() {
            self.nodes[index] = Some(node);
            index
        } else {
            let index = self.nodes.len();
            self.nodes.push(Some(node));
            index
        }
    }

    pub fn detach(&mut self, index: usize) {
        let node = self.nodes[index].as_ref().unwrap();
        let prev = node.prev;
        let next = node.next;

        if let Some(prev_index) = prev {
            self.nodes[prev_index].as_mut().unwrap().next = next;
        } else {
            self.head = next;
        }

        if let Some(next_index) = next {
            self.nodes[next_index].as_mut().unwrap().prev = prev;
        } else {
            self.tail = prev;
        }

        let node = self.nodes[index].as_mut().unwrap();
        node.prev = None;
        node.next = None;
    }

    pub fn push_front(&mut self, index: usize) {
        let old_head = self.head;

        {
            let node = self.nodes[index].as_mut().unwrap();

            node.prev = None;
            node.next = old_head;
        }

        if let Some(old) = old_head {
            self.nodes[old].as_mut().unwrap().prev = Some(index);
        } else {
            self.tail = Some(index);
        }

        self.head = Some(index);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let index = *self.map.get(key)?;

        self.detach(index);
        self.push_front(index);

        self.nodes[index].as_ref().map(|node| &node.value)
    }

    pub fn evict_lru(&mut self) {
        if let Some(index) = self.tail {
            self.detach(index);

            if let Some(node) = self.nodes[index].take() {
                self.map.remove(&node.key);
            }

            self.free_list.push(index);
        }
    }

    pub fn put(&mut self, key: K, value: V) {
        if self.capacity == 0 {
            return;
        }
        if let Some(&index) = self.map.get(&key) {
            let node = self.nodes[index].as_mut().unwrap();
            node.value = value;

            self.detach(index);
            self.push_front(index);

            return;
        }

        let node = Node::new(key.clone(), value);
        let index = self.allocate(node);

        self.map.insert(key, index);
        self.push_front(index);

        // Check capacity
        if self.map.len() > self.capacity {
            self.evict_lru();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LRUCache;

    #[test]
    fn evicts_least_recently_used_key() {
        let mut cache = LRUCache::new(3);
        cache.put("A", 100);
        cache.put("B", 200);
        cache.put("C", 300);

        assert_eq!(cache.get(&"A"), Some(&100));
        cache.put("D", 400);

        assert_eq!(cache.get(&"B"), None);
        assert_eq!(cache.get(&"D"), Some(&400));
        assert_eq!(cache.get(&"A"), Some(&100));
    }

    #[test]
    fn updates_existing_key_and_moves_it_to_front() {
        let mut cache = LRUCache::new(2);
        cache.put("A", 1);
        cache.put("B", 2);
        cache.put("A", 10);
        cache.put("C", 3);

        assert_eq!(cache.get(&"A"), Some(&10));
        assert_eq!(cache.get(&"B"), None);
        assert_eq!(cache.get(&"C"), Some(&3));
    }

    #[test]
    fn zero_capacity_never_stores_values() {
        let mut cache = LRUCache::new(0);
        cache.put("A", 1);

        assert_eq!(cache.get(&"A"), None);
    }
}
