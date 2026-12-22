## Performance Benchmark

Benchmarks were measured on an Apple M2 Max using the `bench` profile (with full link-time optimization enabled); all code paths produced identical fingerprints under deterministic result verification.

- Space usage: 6.48 bits/entry (about 9.88× smaller than raw 64-bit integers)
- `from_sorted` vectorized encoding: 2.41 ns/item
- `from_sorted` scalar encoding: 2.41 ns/item
- `get` random single-point read: 17.73 ns/op
- `get_batch` batch read: 20.00 ns/op
- `next_geq` successor lookup: 50.11 ns/op
- `iter` sequential iteration: 1.51 ns/item
