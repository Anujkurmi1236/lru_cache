# LRU Cache

A simple in-memory **Least Recently Used (LRU)** cache written in Rust. It
stores key-value pairs up to a fixed capacity. When the cache is full, adding a
new key removes the key that has gone unused for the longest time.

## How it works

The cache keeps entries in a doubly linked list, represented by node indexes:

- `head` points to the most recently used entry.
- `tail` points to the least recently used entry.
- A `HashMap` maps each key to its node index for quick lookup.
- A free list reuses node slots after entries are evicted.

### Operation flow

1. **Create:** `LRUCache::new(capacity)` initializes an empty cache.
2. **Insert or update:** `put(key, value)`:
   - Does nothing if capacity is zero.
   - If the key exists, updates its value and moves it to the head.
   - Otherwise, creates a node and puts it at the head.
   - If the cache is now over capacity, evicts the tail.
3. **Look up:** `get(&key)` returns `Some(&value)` when found and moves that
   entry to the head. A missing key returns `None` and does not change order.
4. **Evict:** `evict_lru()` removes the tail entry from the list and map, then
   makes its node slot available for reuse.

For example, inserting `A`, `B`, then `C` makes `C` most recently used and `A`
least recently used. Looking up `A` moves it to the head. If a new key is then
inserted into a full cache, `B` is evicted because it is now the least recently
used.

## Functions

### `LRUCache`

- `new(capacity)`: creates an empty cache with the given maximum number of
  entries.
- `allocate(node)`: stores a node in a new slot or reuses a slot from the free
  list. Returns the slot index.
- `detach(index)`: unlinks the indexed node from the list without removing it
  from the cache.
- `push_front(index)`: links a node at the head, making it most recently used.
- `get(&key)`: looks up a value and refreshes the entry's recency.
- `evict_lru()`: removes the least recently used entry (the tail).
- `put(key, value)`: inserts or updates an entry, and evicts the least recently
  used entry if needed.

`allocate`, `detach`, and `push_front` are helper methods used by the cache's
other operations.

### `Node`

- `Node::new(key, value)`: creates a list node with no previous or next node.
  The links are set when the node is added to the cache's list.

## Example

```rust
let mut cache = LRUCache::new(3);

cache.put("A", 100);
cache.put("B", 200);
cache.put("C", 300);

assert_eq!(cache.get(&"A"), Some(&100)); // A becomes most recently used
cache.put("D", 400);                    // B is evicted
assert_eq!(cache.get(&"B"), None);
```

## Run and test

```sh
cargo run
cargo test
```