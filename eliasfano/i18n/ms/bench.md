## Penilaian Prestasi

Persekitaran penilaian ialah Apple M2 Max, menggunakan fail konfigurasi `bench` (pengoptimuman diaktifkan semasa pautan penuh) untuk ujian sebenar; semua laluan disahkan melalui cap jari hasil deterministik yang konsisten.

- Penggunaan ruang: 6.48 bit/entri (berbanding integer asal 64 bit, ia lebih kecil kira-kira 9.88 kali ganda)
- Pengekodan vektor `from_sorted`: 2.41 ns/item
- Pengekodan skalar `from_sorted`: 2.41 ns/item
- Bacaan titik tunggal rawak `get`: 17.73 ns/op
- Bacaan berkelompok `get_batch`: 20.00 ns/op
- Carian susulan `next_geq`: 50.11 ns/op
- Iterasi berurutan `iter`: 1.51 ns/item
