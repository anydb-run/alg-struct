## Performance Benchmark

Benchmarked on Apple M2 Max using the `bench` profile (optimized with full linking enabled); all paths verified with consistent deterministic checksums.

- Raw sample bytes: 427563 B, encoded bytes: 137305 B (3.11x compression ratio)
- `build` time: 33.29 ns/entry
- `get` point lookup: 556.38 ns/op
- `seek` lookup: 678.30 ns/op
- `iter` sequential iteration: 35.10 ns/entry
- `common_prefix_len` vectorized path: 21.62 ns/op
- `common_prefix_len` scalar path: 151.20 ns/op (6.99x speedup)
