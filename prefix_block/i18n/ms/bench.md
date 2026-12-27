## Penilaian Prestasi

Persekitaran penilaian menggunakan Apple M2 Max, diukur dengan fail konfigurasi `bench` (pengoptimuman diaktifkan untuk pautan penuh), dan semua laluan menghasilkan cap jari pengesahan penentu yang sepadan.

- Bait sampel asal: 427563 B, bait selepas pengekodan: 137305 B (nisbah mampatan 3.11 kali)
- Masa pembinaan `build`: 33.29 ns/entry
- Masa carian titik `get`: 556.38 ns/op
- Masa penentuan kedudukan `seek`: 678.30 ns/op
- Masa laluan berurutan `iter`: 35.10 ns/entry
- Laluan vektor `common_prefix_len`: 21.62 ns/op
- Laluan skalar `common_prefix_len`: 151.20 ns/op (pecutan 6.99 kali)
