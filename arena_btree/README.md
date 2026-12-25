# arena_btree

Compact contiguous byte-arena ordered key-value B-tree with leaf prefix compression and zero-copy bidirectional range iterators, implemented in pure safe Rust with `no_std` + `alloc` support and zero external dependencies.

- Stores all key and value bytes in a single contiguous `Vec<u8>` arena with 16-byte fixed metadata entries.
- Maintains 128-entry B-tree leaves with longest common prefix caching to accelerate binary search on shared-prefix keys.
- Supports tombstones (`None` values), in-place shorter-or-equal value overwrites, and zero-copy forward/reverse `[start, end)` range scans.
