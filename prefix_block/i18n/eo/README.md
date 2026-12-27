# prefix_block

Libraro por koda kaj malkoda de determinismaj, antaŭmetaĵe-inkrementaj, ordigitaj blokoj kun restartpunktoj; subtenas `no_std` kaj pruntajn rigardojn sen kopiado.

Uzas [eliasfano](https://crates.io/crates/eliasfano) por kompakte indeksi la bajtajn ofsetojn de restartpunktoj kaj [fearless_simd](https://crates.io/crates/fearless_simd) por vektorite kalkuli la longon de la komuna antaŭmetaĵo inter najbaraj ŝlosiloj; taŭga por SST-datablokoj kaj kompaktaj metadatumblokoj de objektoj.

${ ./bench.md }

## Trajtoj

- Postulas, ke skribataj ŝlosiloj streĉe kresku laŭ bajta ordo; rifuzas duoblojn aŭ malordigitajn ŝlosilojn.
- Laŭ la restartintervalo konservas kompletajn ŝlosilojn kaj antaŭmetaĵ-inkrementajn sufiksojn, kombinte kun vari-longa entjera kodado por redukti la koston de ripetataj antaŭmetaĵoj.
- Kodas la bajtajn ofsetojn de restartpunktoj per Elias-Fano; la malkodanto lokalizas per duuma serĉado tra senkopia rigardo.
- La fino enhavas magian nombron, version, rezervitajn flagojn kaj longkontrolon; por troigitaj, difektitaj aŭ malvalidaj enigaĵoj ĝi returnas eraron sen kaŭzi kraŝon.
- `get` plenumas serĉon sen stakalo-alkokado kaj returnas pruntan valoran tranĉaĵon; provizas duflankan kursoron por ekordo kaj inversa trairado.
- Pura sekura implemento en Rust, sen `unsafe`.

## Ekzemplo de uzo

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skribu ŝlosilojn de pluraj loktenantaj objektoj, kiuj streĉe kreskas laŭ bajta ordo.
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

  // Kontrolu sen kopii kaj plenumu punktan serĉon.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokigu la unuan ŝlosilon pli grandan ol aŭ egalan al la celo kaj trairu antaŭen.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interfaca priskribo

- `DEFAULT_RESTART_INTERVAL`: konstanto por la defaŭlta intervalo inter restartpunktoj.
- `BlockBuilder`: konstruilo de blokoj, kiu provizas `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` kaj `finish_into`.
- `BlockRef`: senkopia nur-lega rigardo super seriarigitaj bajtoj, kiu provizas `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` kaj `iter`.
- `Cursor`: duflanka kursoro, kiu provizas `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` kaj `seek_to_last`.
- `common_prefix_len`: per vektoraj instrukcioj kalkulas la longon de la plej longa komuna antaŭmetaĵo inter du bajtaj tranĉaĵoj.
- `Error`: erara enumo returnata ĉe malsuko de konstruado aŭ kontrolo; efektivigas `Display` kaj `core::error::Error`.
