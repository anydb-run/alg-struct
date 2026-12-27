# Indeks prefiks byte

`PrefixIndex` membangun snapshot tidak dapat diubah untuk tabel perutean dan langganan yang lebih banyak dibaca. Indeks ini menempatkan cabang berdekatan dalam rentang node berurutan, dan hanya menyimpan satu salinan untuk jalur bersama. Kueri mencocokkan sepanjang satu jalur, tanpa alokasi memori, dan tidak bergantung pada pengkodean karakter.

## Penggunaan

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` mengembalikan jumlah byte prefiks dan referensi nilai, dari terpendek ke terpanjang. Perutean menyaring entri kedaluwarsa terlebih dahulu, lalu mengambil item terakhir. Langganan mempertahankan semua kecocokan. Prefiks kosong cocok dengan kunci apa pun; prefiks berulang mengambil nilai terakhir; beberapa pelanggan dengan prefiks sama harus dikelompokkan terlebih dahulu.

Pembangunan menggunakan pengurutan stabil berdasarkan byte, lalu pengelompokan berdasarkan prefiks bersama. Ketika kueri menemukan node bercabang tunggal atau yang mencakup semua byte pertama, lokasi ditunjukkan langsung; node lainnya menggunakan pencarian biner, lalu membandingkan seluruh label. Jumlah cabang dibatasi oleh rentang nilai satu byte; waktu pemrosesan meningkat linear seiring panjang kunci kueri. Pembaruan memerlukan pembuatan ulang snapshot; selama peralihan, memori harus dicadangkan untuk indeks lama, indeks baru, dan buffer pembangunan.
