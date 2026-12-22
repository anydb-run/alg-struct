# ptr_mph

A PtrHash minimal perfect hashing library for static unique key sets, supporting `no_std` and zero-copy borrowed views. Uses [eliasfano](https://crates.io/crates/eliasfano) to compress overflow remappings, provides byte-key hashing via [ihash](https://crates.io/crates/ihash), and leverages [fearless_simd](https://crates.io/crates/fearless_simd) to accelerate batch hash mixing and bootstrap value computation.

Suitable for scenarios such as dictionary indexing, static routing tables, and read-only key-value snapshots that demand low memory footprint and constant-time lookups.

${ ./bench.md }

## Features

- Employs fixed-width bootstrap values with a 60/30 skewed binning strategy, placing large bins first and pairing them with bounded cuckoo eviction.
- Overflow slots are encoded as a monotonically non-decreasing sequence via [eliasfano](https://crates.io/crates/eliasfano), supporting zero-copy borrowed queries.
- Detects duplicate hashes at build time and rejects input to prevent silent collisions.
- The serialization format includes a magic number and version check; the decoding stage strictly validates header fields, length boundaries, and remapping value ranges.
- Provides `PtrMphRef` to directly borrow serialized bytes with no extra memory allocation or alignment requirements.
- Purely safe Rust implementation with zero `unsafe` code.

## Usage Example

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Build a minimal perfect hash table from a static set of string keys.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verify that each key maps uniquely to a slot in 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Use SIMD to batch-mix query indices.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Construct a zero-copy view directly from serialized bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## API Reference

- `PtrMph`: A minimal perfect hash table that owns the underlying storage, providing `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, and `as_ref`.
- `PtrMphRef`: A zero-copy read-only view based on serialized bytes or a `PtrMph`, providing `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, and `is_empty`.
- `Error`: An error enum returned on construction or decoding failures, implementing `Display` and `core::error::Error`.
