# prefix_block

Perpustakaan pengekodan/penyahkodan blok teratur secara berperingkat dengan awalan titik permulaan semula deterministik, menyokong `no_std` dan paparan pinjaman salinan-sifar.

Menggunakan [eliasfano](https://crates.io/crates/eliasfano) untuk mengindeks secara padat ofset bait titik permulaan semula, dan menggunakan [fearless_simd](https://crates.io/crates/fearless_simd) untuk mengira secara vektor panjang awalan sepunya bagi kunci bersebelahan; sesuai untuk blok data SST dan blok metadata objek padat.

${ ./bench.md }

## Ciri-ciri

- Mewajibkan kunci yang ditulis meningkat mengikut urutan bait; kunci yang berulang atau tidak teratur akan ditolak.
- Menyimpan kunci penuh serta awalan dan sufiks berperingkat mengikut selang permulaan semula, dan menggabungkannya dengan pengekodan integer panjang berubah untuk mengurangkan overhed awalan yang berulang.
- Menggunakan pengekodan Elias-Fano untuk ofset bait titik permulaan semula; bahagian penyahkodan menggunakan paparan salinan-sifar untuk melakukan carian binari.
- Bahagian hujung disertakan dengan nombor ajaib, versi, tanda simpanan dan pengesahan panjang; bagi input yang terpotong, rosak atau berstruktur tidak sah, ia mengembalikan ralat tanpa mencetuskan kegagalan.
- `get` melakukan carian tanpa peruntukan heap dan mengembalikan hirisan nilai pinjaman; ia juga menyediakan kursor dua hala untuk laluan maju dan mundur.
- Pelaksanaan Rust yang selamat sepenuhnya, tanpa sebarang `unsafe`.

## Contoh penggunaan

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Tulis kunci objek berbilang penyewa yang meningkat secara ketat mengikut urutan bait.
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

  // Sahkan tanpa salinan dan laksanakan carian titik.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Cari kedudukan kunci pertama yang lebih besar daripada atau sama dengan sasaran, kemudian lalui ke hadapan.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Penerangan antara muka

- `DEFAULT_RESTART_INTERVAL`: pemalar selang titik permulaan semula lalai.
- `BlockBuilder`: pembina blok yang menyediakan `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` dan `finish_into`.
- `BlockRef`: paparan baca-sahaja salinan-sifar berasaskan bait yang telah diserialkan, menyediakan `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` dan `iter`.
- `Cursor`: kursor dua hala yang menyediakan `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` dan `seek_to_last`.
- `common_prefix_len`: mengira panjang awalan sepunya terpanjang bagi dua hirisan bait berdasarkan arahan vektor.
- `Error`: enumerasi ralat yang dikembalikan apabila pembinaan atau pengesahan gagal; ia melaksanakan `Display` dan `core::error::Error`.
