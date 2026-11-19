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

    fn allocate(&mut self, node:Node<K, V>) -> usize {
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

    fn detach(&mut self, index: usize) {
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

    fn insert_at_head() {}

    fn remove_from_tail() {}

    fn get() {}

    fn put() {}
 
}