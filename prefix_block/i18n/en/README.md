# prefix_block

Deterministic restart-point prefix-incremental ordered block codec library, supporting `no_std` and zero-copy borrowed views.

Uses [eliasfano](https://crates.io/crates/eliasfano) to compactly index restart-point byte offsets, and [fearless_simd](https://crates.io/crates/fearless_simd) to vectorize the computation of shared prefix lengths between adjacent keys. Suitable for SST data blocks and compact object metadata blocks.

${ ./bench.md }

## Features

- Keys must be written in strictly increasing byte order; duplicate or out-of-order keys are rejected
- Stores full keys and prefix-increment suffixes at each restart interval, combining variable-length integer encoding to reduce repeated prefix overhead
- Uses Elias-Fano encoding for restart-point byte offsets; the decoder locates entries via binary search over zero-copy views
- Appends magic number, version, reserved flags, and length checksum at the tail; returns errors for truncated, corrupted, or invalid-layout inputs without triggering crashes
- `get` performs lookup without heap allocation and returns a borrowed value slice; provides a bidirectional cursor for forward and reverse traversal
- Purely safe Rust implementation, zero `unsafe`

## Usage example

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Write multi-tenant object keys in strictly increasing byte order.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Validate with zero copy and perform a point lookup.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Seek to the first key greater than or equal to the target and iterate backward.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interface overview

- `DEFAULT_RESTART_INTERVAL`: Default constant for the restart-point interval
- `BlockBuilder`: Block builder providing `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: Zero-copy read-only view over serialized bytes, providing `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: Bidirectional cursor providing `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: Computes the longest shared prefix length between two byte slices using SIMD instructions
- `Error`: Error enum returned on build or validation failure, implementing `Display` and `core::error::Error`
