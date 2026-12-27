## Pagsusuri sa Performance

Ang environment para sa pagsusuri ay Apple M2 Max, na aktwal na sinubok gamit ang `bench` configuration file (naka-enable ang full-link optimization); lahat ng path ay nakapasa sa fingerprint verification batay sa deterministic na mga resulta, at pare-pareho ang fingerprint.

- Paggamit ng espasyo: 6.48 bits/entry (humigit-kumulang 9.88 beses na mas maliit kumpara sa orihinal na 64-bit integer)
- Vector encoding ng `from_sorted`: 2.41 ns/item
- Scalar encoding ng `from_sorted`: 2.41 ns/item
- Random single-point read ng `get`: 17.73 ns/op
- Batch read ng `get_batch`: 20.00 ns/op
- Paghanap ng susunod na elemento gamit ang `next_geq`: 50.11 ns/op
- Sequential iteration gamit ang `iter`: 1.51 ns/item
