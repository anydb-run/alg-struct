# eliasfano

Pustaka pengekodan dan penyahkodan Elias-Fano padat untuk jujukan `u64` tak menurun secara monoton, menyokong `no_std` dan paparan pinjaman tanpa salinan, serta mempercepat pemisahan dan pemulihan bit tinggi-rendah secara pukal melalui [fearless_simd](https://crates.io/crates/fearless_simd).

Sesuai untuk senario jujukan integer teratur yang sensitif ruang, seperti indeks ofset blok SST dan senarai terbalik.

${ ./bench.md }

## Ciri-ciri

- Storan gabungan tatasusunan bit rendah yang padat dan peta bit bit tinggi berpengekodan unari, dengan penggunaan ruang yang menghampiri batas bawah teori maklumat
- Indeks `select1` yang disampel secara berkala, menyokong bacaan rawak masa malar dan pertanyaan susulan yang pantas
- Format penjujukan disertakan dengan nombor magik dan pengesahan versi; peringkat penyahkodan mengesahkan dengan ketat panjang, bit padding, indeks pensampelan, sempadan limpahan dan sifat monoton
- Menyediakan `EliasFanoRef` untuk meminjam bait bersiri secara langsung, tanpa peruntukan memori tambahan atau keperluan penjajaran
- Pelaksanaan Rust yang selamat sepenuhnya, tanpa sebarang `unsafe`

## Contoh penggunaan

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Bina jujukan ofset tak menurun secara monoton, seperti kedudukan blok SST atau senarai terbalik.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Bacaan rawak dan pertanyaan susulan.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Bacaan rawak secara pukal.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Bina paparan tanpa salinan terus daripada bait bersiri.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Penerangan antara muka

- `EliasFano`: Struktur pengekodan dan penyahkodan yang memiliki storan asas, menyediakan `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Paparan baca-sahaja tanpa salinan berasaskan bait bersiri atau `EliasFano`, menyediakan `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Iteratif yang menelusuri semua nilai mengikut urutan, melaksanakan `Iterator` dan `ExactSizeIterator`
- `Error`: Enum ralat yang dikembalikan apabila pengekodan atau pengesahan gagal, melaksanakan `Display` dan `core::error::Error`
