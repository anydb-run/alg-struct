# prefix_block

Pustaka penyandian dan penyandian balik blok terurut inkremental berawalan dengan titik mulai ulang deterministik, mendukung `no_std` dan tampilan pinjaman tanpa penyalinan.

Menggunakan [eliasfano](https://crates.io/crates/eliasfano) untuk mengindeks secara ringkas offset byte titik mulai ulang, serta menggunakan [fearless_simd](https://crates.io/crates/fearless_simd) untuk menghitung secara tervektorisasi panjang awalan bersama kunci-kunci bersebelahan. Cocok untuk blok data SST dan blok metadata objek ringkas.

${ ./bench.md }

## Fitur

- Kunci yang ditulis wajib meningkat secara ketat berdasarkan urutan byte; kunci duplikat atau tidak berurutan akan ditolak.
- Menyimpan kunci lengkap dan sufiks inkremental awalan sesuai interval mulai ulang, digabungkan dengan pengodean bilangan bulat panjang variabel untuk mengurangi overhead awalan berulang.
- Menggunakan pengodean Elias-Fano untuk offset byte titik mulai ulang; sisi penyandian balik menentukan posisi melalui pencarian biner pada tampilan tanpa penyalinan.
- Bagian akhir dilengkapi angka magis, versi, flag cadangan, dan verifikasi panjang. Input yang terpotong, rusak, atau bertata letak tidak sah akan mengembalikan kesalahan tanpa memicu kegagalan program.
- `get` melakukan pencarian tanpa alokasi heap dan mengembalikan irisan nilai pinjaman, serta menyediakan kursor dua arah untuk penelusuran maju maupun mundur.
- Implementasi Rust sepenuhnya aman, tanpa `unsafe`.

## Contoh penggunaan

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Menulis kunci objek multi-tenant yang meningkat secara ketat berdasarkan urutan byte.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Melakukan verifikasi tanpa penyalinan dan menjalankan pencarian titik.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Menemukan kunci pertama yang lebih besar dari atau sama dengan target, lalu menelusuri ke belakang.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Deskripsi antarmuka

- `DEFAULT_RESTART_INTERVAL`: Konstanta interval titik mulai ulang default.
- `BlockBuilder`: Pembuat blok, menyediakan `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`.
- `BlockRef`: Tampilan baca-saja tanpa penyalinan berbasis byte terserialisasi, menyediakan `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`.
- `Cursor`: Kursor dua arah, menyediakan `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`.
- `common_prefix_len`: Menghitung panjang awalan bersama terpanjang antara dua irisan byte berdasarkan instruksi vektor.
- `Error`: Enum kesalahan yang dikembalikan saat pembuatan atau verifikasi gagal, mengimplementasikan `Display` dan `core::error::Error`.
