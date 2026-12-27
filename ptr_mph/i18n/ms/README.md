# ptr_mph

Pustaka hash sempurna minimum PtrHash untuk koleksi kunci unik statik, menyokong `no_std` dan paparan pinjaman salinan-sifar, menggunakan [eliasfano](https://crates.io/crates/eliasfano) untuk memampatkan pemetaan semula limpahan, menyediakan hash kunci bait melalui [ihash](https://crates.io/crates/ihash), serta memanfaatkan [fearless_simd](https://crates.io/crates/fearless_simd) untuk mempercepat campuran hash pukal dan pengiraan nilai panduan.

Sesuai untuk senario seperti indeks kamus, jadual laluan statik, dan petikan kunci-nilai baca-sahaja yang mengutamakan penggunaan memori rendah serta penentuan kedudukan masa malar.

${ ./bench.md }

## Ciri-ciri

- Menggunakan nilai panduan lebar tetap dan strategi pengasingan terpencong 60/30, dengan tong besar diletakkan terlebih dahulu dan digabungkan dengan penyingkiran burung kukuk terbatas
- Slot limpahan dikodkan sebagai jujukan tidak menurun secara monoton menggunakan [eliasfano](https://crates.io/crates/eliasfano), menyokong pertanyaan pinjaman salinan-sifar
- Mengesan hash berulang semasa peringkat pembinaan dan menolak input untuk mengelakkan konflik senyap
- Format penjujukan mengandungi nombor magik dan pengesahan versi; peringkat penyahkodan mengesahkan dengan ketat medan pengepala, sempadan panjang, dan julat nilai pemetaan semula
- Menyediakan `PtrMphRef` untuk meminjam bait yang dijajarkan secara langsung, tanpa peruntukan memori tambahan atau keperluan penjajaran
- Pelaksanaan Rust yang selamat sepenuhnya, tanpa sebarang `unsafe`

## Contoh penggunaan

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bina jadual hash sempurna minimum berdasarkan koleksi kunci rentetan statik.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Sahkan setiap kunci dipetakan secara unik ke slot dalam julat 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Gunakan SIMD untuk mencampur indeks pertanyaan secara pukal.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Bina paparan salinan-sifar terus daripada bait yang dijajarkan.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Penerangan antara muka

- `PtrMph`: Jadual hash sempurna minimum yang memiliki storan asas, menyediakan `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: Paparan baca-sahaja salinan-sifar berdasarkan bait yang dijajarkan atau `PtrMph`, menyediakan `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: Enum ralat yang dikembalikan semasa kegagalan pembinaan dan penyahkodan, melaksanakan `Display` dan `core::error::Error`
