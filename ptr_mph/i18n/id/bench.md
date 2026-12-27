## Evaluasi Kinerja

Lingkungan evaluasi menggunakan Apple M2 Max, diukur secara langsung dengan konfigurasi `bench` (dioptimalkan saat tautan penuh diaktifkan); sampel 200.000 kunci lolos validasi bijeksi penuh dan konsistensi vektor/skalar.

- Penggunaan ruang: 2,662 bits/key
- Waktu konstruksi: 15,79 ms
- Kueri titik tunggal `index_hash`: 4,91 ns/op
- Kueri tampilan zero-copy `PtrMphRef::index_hash`: 4,05 ns/op
- Kueri batch vektor `index_batch`: 3,68 ns/op
- Kueri batch skalar `index_batch`: 3,78 ns/op (percepatan 1,03 kali)
