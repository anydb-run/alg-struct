# prefix_block

Detenminadong library para sa pag-encode at pag-decode ng mga bloke na may prefix-incremented na pagkakasunod-sunod, na sumusuporta sa `no_std` at zero-copy na mga borrowed view.

Gumagamit ng [eliasfano](https://crates.io/crates/eliasfano) para sa compact na pag-index sa mga byte offset ng restart point, at [fearless_simd](https://crates.io/crates/fearless_simd) para sa vectorized na pagkalkula ng haba ng shared prefix sa magkakatabing key; angkop para sa mga SST data block at compact object metadata block.

${ ./bench.md }

## Mga feature

- Mahigpit na kinakailangan na ang mga isinusulat na key ay tumaas ayon sa byte order; tinatanggihan ang mga duplicate o di-sunod-sunod na key
- Iniimbak ang buong key at ang prefix-incremented na suffix ayon sa restart interval, at pinagsasama ito sa variable-length integer encoding para mabawasan ang overhead ng mga paulit-ulit na prefix
- Gumagamit ng Elias-Fano encoding para sa mga byte offset ng restart point; sa panig ng pag-decode, ginagamit ang zero-copy view para sa binary search-based na pagtukoy ng lokasyon
- Mayroong magic number, bersyon, reserved flags, at length check sa dulo; para sa truncated, sira, o ilegal na layout na input, nagbabalik ito ng error sa halip na mag-trigger ng crash
- Walang heap allocation ang `get` sa paghahanap, at nagbabalik ito ng isang borrowed value slice; nagbibigay din ito ng bidirectional cursor para sa sunud-sunod at pabalik na pag-traverse
- Purong safe na implementasyon sa Rust, walang `unsafe`

## Halimbawa ng paggamit

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Isulat ang mga multi-tenant object key na mahigpit na tumataas ayon sa byte order.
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

  // Magsagawa ng zero-copy na validation at point query.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Tukuyin ang unang key na mas malaki o katumbas ng target, at mag-traverse pasulong.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Paliwanag sa interface

- `DEFAULT_RESTART_INTERVAL`: default na constant para sa pagitan ng mga restart point
- `BlockBuilder`: block builder na nagbibigay ng `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, at `finish_into`
- `BlockRef`: zero-copy na read-only view batay sa serialized bytes, na nagbibigay ng `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, at `iter`
- `Cursor`: bidirectional cursor na nagbibigay ng `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, at `seek_to_last`
- `common_prefix_len`: kinakalkula ang haba ng pinakamahabang shared prefix sa pagitan ng dalawang byte slice gamit ang vector instructions
- `Error`: error enum na ibinabalik kapag nabigo ang pagbuo o validation; nagpapatupad ng `Display` at `core::error::Error`
