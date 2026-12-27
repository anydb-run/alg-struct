# eliasfano

Pustaka dekode/kode Elias-Fano yang ringkas untuk urutan `u64` monoton non-menurun, mendukung `no_std` dan tautan pinjam tanpa salinan, serta mempercepat pemisahan dan pemulihan bit tinggi dan rendah secara massal melalui [fearless_simd](https://crates.io/crates/fearless_simd).

Cocok untuk skenario urutan integer terurut yang sensitif ruang, seperti indeks offset blok SST dan daftar terbalik.

${ ./bench.md }

## Fitur

- Penyimpanan menggabungkan array bit rendah yang ringkas dengan bitmap bit tinggi berkode unary, ruangnya mendekati batas bawah teori informasi.
- Menggunakan indeks `select1` yang disampel secara berkala, mendukung pembacaan acak dalam waktu konstan dan pencarian penerus yang cepat.
- Format serialisasi dilengkapi penanda dan verifikasi versi; tahap dekoding memverifikasi secara ketat panjang, bit pengisi, indeks sampel, batas overflow, dan sifat monoton.
- Menyediakan `EliasFanoRef` untuk langsung meminjam byte yang telah diserialisasi, tanpa alokasi memori tambahan maupun persyaratan penyelarasan.
- Implementasi Rust yang sepenuhnya aman, tanpa `unsafe`.

## Contoh penggunaan

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Membangun urutan offset monoton non-menurun, seperti posisi blok SST atau daftar terbalik.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Melakukan pembacaan acak dan pencarian penerus.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Melakukan pembacaan acak secara massal.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Membuat tautan tanpa salinan langsung dari byte yang telah diserialisasi.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Deskripsi antarmuka

- `EliasFano`: Struktur dekode/kode yang memiliki penyimpanan dasar, menyediakan `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`.
- `EliasFanoRef`: Tautan baca-saja tanpa salinan yang berbasis byte yang telah diserialisasi atau `EliasFano`, menyediakan `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`.
- `Iter`: Iterator yang menelusuri semua nilai secara berurutan, mengimplementasikan `Iterator` dan `ExactSizeIterator`.
- `Error`: Enum kesalahan yang dikembalikan saat pengodean atau verifikasi gagal, mengimplementasikan `Display` dan `core::error::Error`.
