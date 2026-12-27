## Evaluasyon ng Performance

Ang pagsusulit ay isinagawa sa Apple M2 Max, gamit ang `bench` config file (optimization habang naka-full-link), ang 200,000-key sample ay pumasa sa kumpletong bijection at vector/scalar consistency verification.

- Espasyo na ginagamit: 2.662 bits/key
- Oras ng pagbuo: 15.79 ms
- `index_hash` single query: 4.91 ns/op
- `PtrMphRef::index_hash` zero-copy view query: 4.05 ns/op
- `index_batch` vector batch query: 3.68 ns/op
- `index_batch` scalar batch query: 3.78 ns/op (1.03x speedup)
