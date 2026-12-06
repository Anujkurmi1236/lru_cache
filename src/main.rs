mod node;
mod lru;

use lru::LRUCache;

fn main() {
    let mut cache = LRUCache::new(3);

    cache.put("A", 100);
    cache.put("B", 200);
    cache.put("C", 300);

    println!("{:?}", cache.get(&"A"));

    cache.put("D", 400);

    println!("{:?}", cache.get(&"B"));
    println!("{:?}", cache.get(&"D"));
}
