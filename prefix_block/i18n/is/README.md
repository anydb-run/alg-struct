# prefix_block

Skilgreind kóðunar- og afkóðunarbílótek fyrir röðaðar blokkir með endurræsipunktum og áheyrnaraukningum, sem styður `no_std` og núllafritandi lánsýnum.

Notar [eliasfano](https://crates.io/crates/eliasfano) til þjappaðra vísanna á bítafærslum endurræsipunkta og [fearless_simd](https://crates.io/crates/fearless_simd) til vigraðra útreikninga á lengd sameiginlegra áheyrna milli aðliggjandi lykla. Hentar vel fyrir SST-gagnablokkir og þjappaðar hlutmetaupplýsingablokkir.

${ ./bench.md }

## Eiginleikar

- Kröfur eru hertar um að skráðir lyklar aukist eftir bítaröð; tvíteknu eða óraðaðir lyklar eru hafnaðir
- Geymir heila lykla ásamt áheyrnaraukningum og eftirheyrnum eftir endurræsibilum og minnkar endurtekna áheyrnarútgjöld með heiltölukóðun með breytilegum bitafjölda
- Notar Elias-Fano-kóðun á bítafærslum endurræsipunkta; afkóðunin staðsetur þá með tvíundarsleitni í núllafritandi sýni
- Endinn inniheldur töframynstur, útgáfunúmer, varaeinkenni og lengdareftirlit; skert, skemmd eða ólögleg inntaksuppsetning skilar villu í stað hruns
- `get` leitar án minnisúthlutunar og skilar sniði af lánumu gildi; tvíhliða vísa styður bæði fram- og afturhliða ferðalög
- Hreinlega örugg Rust-útfærsla, án nokkurs `unsafe`

## Notkunarprófun

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skráðu lykla margra leigjenda sem aukast strangt eftir bítaröð.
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

  // Staðfestu með núllafritun og framkvæmdu punktaleit.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Finndu fyrsta lykilinn sem er stærri en eða jafn markinu og færist áfram.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Skýring á viðmótum

- `DEFAULT_RESTART_INTERVAL`: fasti fyrir sjálfgefna endurræsibilin
- `BlockBuilder`: blokkagerðarmaður sem býður upp á `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: núllafritandi, aðeins-lestrasýni á grunni staðlaðra bíta, sem býður upp á `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: tvíhliða vísa sem býður upp á `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: reiknar lengd lengstu sameiginlegrar áheyrnar milli tveggja bítasniða með vigraðum leiðbeiningum
- `Error`: villuupptalning sem skilist þegar smíði eða staðfesting mistekst; útfærir `Display` og `core::error::Error`
