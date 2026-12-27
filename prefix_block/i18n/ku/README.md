# prefix_block

Paketa kod-baskirinê ya blokan rêzkirî bi xalên restartê erêkirî û zêdekirina pêşgotî, piştgiriya `no_std` û nêrînên jêbirî yên bê-kopî.

Bi [eliasfano](https://crates.io/crates/eliasfano) indextora fêkin a rêjeyên bytê yên xalên restartê, bi [fearless_simd](https://crates.io/crates/fearless_simd) hesabkirina vektorkirî ya dirêjahiya pêşgotiya hevbeş a navbera karan nêzîk, guncav ji bo blokan daneyê SST û blokan metadata yên objeyên fêkin.

${ ./bench.md }

## Taybetmendî

- Bi qasî xweşî ji karan nivîsînê heta rêza bytê zêdekirî ye, karan dubare an bê-rêyî red dike
- Di navbera restartê de karan tevahî û bûnîna zêdekirina pêşgotiyê hilgirin, bi kodkirina hejmarên dirêjahî guherbar re tevlihevî da ku xerciya pêşgotiyên dubare kêm bike
- Kodkirina Elias-Fano ji bo rêjeyên bytê yên xalên restartê bikar tîne, alîya kod-baskirinê bi nêrîna bê-kopî ve gihandina du-beşî dike
- Lûg bi hejmarê jado, versiyon, nîşanên rezervkirî û kontrolkirina dirêjahiyê; ji bo inputên qutkirî, xirabkirî an avakirina bê-qanûnî şaşeyî vedigerîne bêyî krîşê
- `get` lêgerîna bê-heap-vebijînê dike û qutiyekî nirxê jêbirî vedigerîne, nîşankerê du-aliyî peyda dike ku deste dide guherandina rêzkirî û berevajî
- Asta Rust a bi temenî ewle, sifir `unsafe`

## Nîşandana bikaranînê

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Karan objektayên pir-mlêkdar bi rêza bytê ya bi qasî xweşî zêdekirî dinivîse.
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

  // Kontrolkirina bê-kopî û pêkanîna lêgerîna xalî.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Giheştina kera yekem ê mezintir an wekî armancê û guherandina paşverû.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Ravekirina navbera

- `DEFAULT_RESTART_INTERVAL`: sabîta navbera xalên restartê ya berdest
- `BlockBuilder`: ava-kirina blokê, peyda dike `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: nêrîna tenê-xwendinê ya bê-kopî ya li ser bytên seriyalkirî, peyda dike `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: nîşankerê du-aliyî, peyda dike `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: bi navbera amrên vektorê dirêjahiya herî dirêj a pêşgotiya hevbeş a du qutiyên bytê hesab dike
- `Error`: enuma şaşeyan a ku dema ava-kirin an kontrolkirin serkevtinê nake vedigerîne, `Display` û `core::error::Error` dimeşîne
