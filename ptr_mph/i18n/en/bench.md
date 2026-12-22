## Performance Benchmarks

Measured on an Apple M2 Max using the `bench` profile (with full LTO enabled); a 200,000-key sample passed full bijection and vector/scalar consistency checks.

- Space usage: 2.662 bits/key
- Build time: 15.79 ms
- `index_hash` point lookup: 4.91 ns/op
- `PtrMphRef::index_hash` zero-copy view lookup: 4.05 ns/op
- `index_batch` vectorized batch lookup: 3.68 ns/op
- `index_batch` scalar batch lookup: 3.78 ns/op (1.03x speedup)
