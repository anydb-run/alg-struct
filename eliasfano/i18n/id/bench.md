## Penilaian Kinerja

Lingkungan pengujian menggunakan Apple M2 Max dengan file konfigurasi `bench` (optimasi saat full linking diaktifkan), hasil diukur secara langsung. Semua jalur telah diverifikasi memiliki sidik jari hasil deterministik yang konsisten.

- Penggunaan ruang: 6,48 bits/entry (sekitar 9,88 kali lebih kecil dibanding integer asli 64 bit)
- Pengodean vektor `from_sorted`: 2,41 ns/item
- Pengodean skalar `from_sorted`: 2,41 ns/item
- Pembacaan titik acak tunggal `get`: 17,73 ns/op
- Pembacaan batch `get_batch`: 20,00 ns/op
- Pencarian penerus `next_geq`: 50,11 ns/op
- Iterasi berurutan `iter`: 1,51 ns/item
