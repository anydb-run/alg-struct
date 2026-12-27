# prefix_block

Deterministiskt codec-bibliotek för ordnade block med restartpunkter och prefixdeltar, stödjer `no_std` och zero-copy lån-vyer.

Använder [eliasfano](https://crates.io/crates/eliasfano) för kompakt indexering av restartpunkters byteoffsetter, använder [fearless_simd](https://crates.io/crates/fearless_simd) för vektoriserad beräkning av den gemensamma prefixlängden mellan intilliggande nycklar, lämpat för SST-datablock och kompakta objektmetadata-block.

${ ./bench.md }

## Funktioner

- Kräver strikt att skrivna nycklar är i ökande byteordning, avvisar dubbletter eller nycklar i fel ordning
- Lagrar kompletta nycklar och prefixdeltasuffix vid restartintervall, kombinerat med kodning med variabellängd för heltal för att minska kostnaden för upprepade prefix
- Använder Elias-Fano-kodning för restartpunkters byteoffsetter, avkodningssidan lokaliserar via binärsökning genom zero-copy-vyer
- Föteln innehåller magiskt tal, version, reserverade flaggor och längdkontroll, returnerar fel för avhuggna, skadade eller olagliga layoutindata utan att orsaka krasch
- `get` utför sökning utan heap-allokeringar och returnerar en lånad värdeslice, tillhandahåller dubbelriktad markör som stödjer fram- och baklänges genomsökning
- Helt säker Rust-implementering, noll `unsafe`

## Användningsexempel

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skriver nycklar för flerobjekt i strikt bytevis stigande ordning.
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

  // Verifierar och utför punktfråga med nollkopiering.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Posisera till den första nyckeln som är större än eller lika med målet, och iterera bakåt.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Gränssnitt

- `DEFAULT_RESTART_INTERVAL`: Standardintervall för restartpunkter
- `BlockBuilder`: Blockbyggare, tillhandahåller `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: en nollkopierande skrivskyddad vy baserad på serialiserade bytes, tillhandahåller `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: en bilriktad pekare, tillhandahåller `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: beräknar längden på det gemensamma prefixet mellan två byte-segment baserat på vektorinstruktioner
- `Error`: ett fel-enum som returneras vid misslyckad konstruktion eller validering, implementerar `Display` och `core::error::Error`
