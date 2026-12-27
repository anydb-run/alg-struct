# ptr_mph

Perpustakaan minimal perfect hashing PtrHash untuk himpunan kunci unik statis, mendukung `no_std` dan view peminjaman zero-copy, menggunakan [eliasfano](https://crates.io/crates/eliasfano) untuk kompresi pemetaan ulang overflow, menyediakan hash kunci byte melalui [ihash](https://crates.io/crates/ihash), serta mempercepat pencampuran hash batch dan perhitungan nilai pandu dengan [fearless_simd](https://crates.io/crates/fearless_simd).

Cocok untuk skenario seperti indeks kamus, tabel rute statis, dan snapshot kunci-nilai hanya-baca yang menuntut penggunaan memori rendah dan penentuan lokasi dalam waktu konstan.

${ ./bench.md }

## Fitur

- Menggunakan nilai pandu berlebar tetap dan strategi pembucketan bias 60/30, bucket besar diprioritaskan penempatannya dengan eviksi cuckoo berbatas
- Slot overflow dienkod dengan [eliasfano](https://crates.io/crates/eliasfano) menjadi urutan monoton tidak menurun, mendukung kueri peminjaman zero-copy
- Mendeteksi hash duplikat saat konstruksi dan menolak input, menghindari konflik diam-diam
- Format serialisasi mencakup pemeriksaan magic number dan versi; tahap decoding memverifikasi dengan ketat bidang header, batas panjang, dan domain nilai pemetaan ulang
- Menyediakan `PtrMphRef` untuk meminjam byte serialisasi secara langsung, tanpa alokasi memori tambahan dan persyaratan perataan
- Implementasi Rust aman murni, nol `unsafe`

## Demo Penggunaan

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bangun tabel hash minimal perfect berdasarkan himpunan kunci string statis.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifikasi bahwa setiap kunci dipetakan secara unik ke slot dalam 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Gunakan pencampuran batch SIMD untuk mengkueri indeks.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstruksi view zero-copy langsung dari byte serialisasi.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Spesifikasi Antarmuka

- `PtrMph`: tabel hash minimal perfect yang memiliki penyimpanan lapisan bawah, menyediakan `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: view hanya-baca zero-copy berdasarkan byte serialisasi atau `PtrMph`, menyediakan `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: enumerasi kesalahan yang dikembalikan saat konstruksi atau decoding gagal, mengimplementasikan `Display` dan `core::error::Error`
