# eliasfano

A compact Elias-Fano codec for monotonically non-decreasing `u64` sequences, with `no_std` support and zero-copy borrow views, and accelerated batch high/low-bit splitting and reconstruction via [fearless_simd](https://crates.io/crates/fearless_simd).

Suitable for space-sensitive ordered integer sequence scenarios such as SST block offset indexes and inverted lists.

${ ./bench.md }

## Features

- Combined storage of a bit-packed low-bit array and a unary-coded high-bit bitmap, approaching the information-theoretic lower bound in space
- Periodically sampled `select1` indexes enable constant-time random access and fast successor queries
- The serialization format includes a magic number and version check; the decoding phase strictly validates length, padding bits, sample indexes, overflow boundaries, and monotonicity
- `EliasFanoRef` borrows serialized bytes directly with no additional memory allocation or alignment requirement
- Pure safe Rust implementation with zero `unsafe`

## Usage

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Build a monotonically non-decreasing offset sequence, e.g., SST block positions or an inverted list.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Random access and successor queries.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batch random access.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construct a zero-copy view directly from serialized bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## API

- `EliasFano`: an owning codec struct providing `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: a zero-copy read-only view over serialized bytes or an `EliasFano` instance, providing `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: an iterator that traverses all values in order; implements `Iterator` and `ExactSizeIterator`
- `Error`: an error enum returned on encoding or validation failure; implements `Display` and `core::error::Error`
