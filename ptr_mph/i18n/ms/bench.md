## Penilaian Prestasi

Persekitaran penilaian menggunakan Apple M2 Max dengan fail konfigurasi `bench` (pengoptimuman semasa pautan penuh), disahkan secara praktikal dengan sampel 200,000 kunci melalui pemetaan bijeksi lengkap serta semakan ketekalan vektor/skalar.

- Penggunaan ruang: 2.662 bits/kunci
- Masa pembinaan: 15.79 ms
- Cari titik tunggal `index_hash`: 4.91 ns/op
- Cari paparan tanpa salinan `PtrMphRef::index_hash`: 4.05 ns/op
- Cari kelompok vektor `index_batch`: 3.68 ns/op
- Cari kelompok skalar `index_batch`: 3.78 ns/op (pecutan 1.03 kali)
