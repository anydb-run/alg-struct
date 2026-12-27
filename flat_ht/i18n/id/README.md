# flat_ht

Pustaka tabel hash datar untuk deteksi vektor pada operator join hash, agregasi hash, dan deduplikasi di basis data; implementasi Rust murni tanpa kode tidak aman dan mendukung `no_std`. Berkat [fearless_simd](https://crates.io/crates/fearless_simd), 16 byte kontrol dicocokkan secara paralel dalam satu operasi, dikombinasikan dengan sidik jari 7 bit dan faktor beban maksimum 87,5% untuk meningkatkan kepadatan kecocokan cache.

## Fitur

- Grup kontrol vektor 16 slot: `match_byte` menyaring byte kontrol secara paralel; satu bacaan baris cache saja sudah cukup untuk mengeliminasi sebagian besar deteksi yang tidak valid
- `FlatMultiMap`: menyertakan daftar tautan baris tertanam, menghitung beban per slot hash yang berbeda; kemiringan kunci duplikat tidak memicu perluasan yang tidak perlu, dan jika melampaui batas indeks 32 bit akan mengembalikan kesalahan eksplisit
- `FlatGroupTable`: mengalokasikan nomor grup padat yang berurutan untuk agregasi hash dan deduplikasi; data kunci tetap berada di buffer kolom eksternal atau memory pool tanpa perlu disalin
- Implementasi tanpa `unsafe`, mendukung `no_std` ditambah `alloc`

## Contoh Penggunaan

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Pemetaan multivalue pada sisi build join hash, mendukung kunci duplikat dan baris bernilai null.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabel nomor grup berurutan untuk agregasi hash dan deduplikasi.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Deskripsi Antarmuka

- `FlatMultiMap` dan `ChainIter`: tabel hash dengan daftar tautan baris multivalue serta iterator berantai, menyediakan `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tabel hash dengan nomor grup padat, menyediakan `find`, `find_or_insert`, `clear`
- `match_byte`: fungsi pencocokan vektor untuk grup kontrol 16 byte
- `Error`: enumerasi kesalahan akibat indeks melebihi batas
