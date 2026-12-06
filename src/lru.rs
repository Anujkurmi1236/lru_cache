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

    pub fn allocate(&mut self, node:Node<K, V>) -> usize {
        // Check the free list first
        // reuse the recycled slot 
        // return the index
        // No free slot available
        // compute the new index
        // append the node and return the index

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
        // borrowing the target node
        // copying the target node's prev and next
        // updating the prev nodes forward link
        // if no preceder target should be head
        // fix up nodes backward link
        // if no successor target should be tail
        // re borrow the target node mutably
        // clear the target node's prev and next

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
        self.nodes[index] = None;
    }

    pub fn push_front(&mut self, index: usize) {


        let old_head = self.head;

        {
            let node = self.nodes[index].as_mut().unwrap();

            node.prev = None;
            node.next = old_head;
        }

        if let Some(old) = old_head {
            self.nodes[old].as_mut().unwrap().prev =
                Some(index);
        } else {
            self.tail = Some(index);
        }

        self.head = Some(index);
    }

    pub fn remove_from_tail(&mut self) {

        if let Some(index) = self.tail {
            self.detach(index);

            if let Some(node) = self.nodes[index].take() {
                self.map.remove(&node.key);
            }

            self.free_list.push(index);
        }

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