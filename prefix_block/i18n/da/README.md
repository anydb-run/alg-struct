# prefix_block

Deterministisk genstartspunkt-præfix, inkrementelt ordnet blok-kodnings- og afkodningsbibliotek, der understøtter `no_std` og nulkop

Bruger [eliasfano](https://crates.io/crates/eliasfano) til kompakt indeksering af byteoffsets for genstartspunkter og [fearless_simd](https://crates.io/crates/fearless_simd) til vektoriseret beregning af den fælles præfikslængde mellem tilstødende nøgler; velegnet til SST-datablokke og kompakte metadatablokke for objekter.

${ ./bench.md }

## Funktioner

- Kræver strengt stigende byteorden for skrevne nøgler; afviser duplikater og nøgler i forkert rækkefølge
- Gemmer fulde nøgler og præfiksbaserede inkrementelle suffiks ved hvert genstartinterval; kombineres med variabelt lange heltal til at reducere omkostningerne ved gentagne præfikser
- Bruger Elias-Fano-kodning til byteoffsets for genstartspunkter; decoderen lokaliserer dem binært via zero-copy-visninger
- Tærillen bærer et magisk tal, en versionsmarkør, reserverede flags og en længdekontrol; beskårne, beskadigede eller ugyldige input returnerer fejl uden at udløse et sammenbrud
- `get` udfører søgning uden heap-allokering og returnerer et lånt værdislice; tilbyder en tovejsmarkør til sekventiel og omvendt iteration
- Ren sikker Rust-implementering med nul `unsafe`

## Brugsdemonstration

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skriver multi-tenant objektnøgler i strengt stigende byteorden.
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

  // Udfører zero-copy-validering og en punktsøgning.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokalisere den første nøgle større end eller lig med målet og iterere fremad.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Grænsefladebeskrivelse

- `DEFAULT_RESTART_INTERVAL`: konstant for standardgenstartinterval
- `BlockBuilder`: blokkonstruktør; tilbyder `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: zero-copy kun-læsevisning baseret på serialiserede bytes; tilbyder `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: tovejsmarkør; tilbyder `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: beregner den længste fælles præfikslængde mellem to byteslices ved hjælp af vektorinstruktioner
- `Error`: fejlenum der returneres ved konstruktion- og valideringsfejl; implementerer `Display` og `core::error::Error`
