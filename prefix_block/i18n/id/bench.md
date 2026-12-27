## Penilaian Kinerja

Lingkungan pengujian: Apple M2 Max, menggunakan profil konfigurasi `bench` (optimasi saat tautan penuh aktif) untuk pengukuran langsung; seluruh jalur lolos verifikasi sidik jari deterministik secara konsisten.

- Byte sampel mentah: 427563 B, byte setelah pengodean: 137305 B (rasio kompresi 3,11 kali)
- Durasi `build`: 33.29 ns/entry
- Durasi `get` (pencarian titik): 556.38 ns/op
- Durasi `seek` (penentuan posisi): 678.30 ns/op
- Durasi `iter` (penelusuran berurutan): 35.10 ns/entry
- Jalur vektor `common_prefix_len`: 21.62 ns/op
- Jalur skalar `common_prefix_len`: 151.20 ns/op (percepatan 6,99 kali)
