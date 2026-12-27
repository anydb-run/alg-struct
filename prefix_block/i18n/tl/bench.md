## Pagsusuri sa Performance

Ang pagsusuring environment ay Apple M2 Max, gamit ang `bench` configuration file (naka-optimize para sa full-link), naka-measure sa actual; lahat ng path ay nakapasa sa deterministic validation na may magkakatulad na fingerprint.

- Orihinal na bytes ng sample: 427563 B, bytes pagkatapos i-encode: 137305 B (3.11x compression ratio)
- Oras ng `build`: 33.29 ns/entry
- Oras ng `get` (point lookup): 556.38 ns/op
- Oras ng `seek` (pag-locate): 678.30 ns/op
- Oras ng `iter` (sequential traversal): 35.10 ns/entry
- `common_prefix_len` vector path: 21.62 ns/op
- `common_prefix_len` scalar path: 151.20 ns/op (6.99x speedup)
