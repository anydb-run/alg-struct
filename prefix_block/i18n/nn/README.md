# prefix_block

Deterministisk kodek-bibliotek for ordenlege blokkar med prefiksdifferanse og faste startpunkt, med støtte for `no_std` og nullkopierte lånte visingar.

Brukar [eliasfano](https://crates.io/crates/eliasfano) for kompakt indeks av byteoffsetar til startpunkt og [fearless_simd](https://crates.io/crates/fearless_simd) for vektorisert utrekning av felles prefikslengd mellom nabonøklar, eigna for SST-datablokkar og kompakte objektmetadatablokkar.

${ ./bench.md }

## Funksjonar

- Krev at nøklar skrivast i strengt aukande byteordning, avviser dupliserte eller feilordna nøklar
- Lagrar heile nøklar og prefiksdifferanse-suffiks ved kvart startpunktintervall, i kombinasjon med variabelt lang heiltauskoding for å halde overhengen frå gjentekne prefiks låg
- Brukar Elias-Fano-koding for byteoffsetar til startpunkt, avkodinga lokaliserer posisjon med binærsøking gjennom nullkopierte visingar
- Innhaldet sluttar med magisk tal, versjon, reserverte flagg og lengdeskjaling; avlaga, skadde eller ugyldige inndata gir feil i staden for krasj
- `get` utfører søk utan heap-tilvising og returnerer eit lånt verdisnitt, to-vegs markør støttar både rekkjefølgd og omvendt traversal
- Heilt tryg Rust-implementering, ingen `unsafe`

## Brukardøme

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skriv fleirhyarobjektnøklar med strengt aukande byteordning.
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

  // Nullkopiert validering og utføring av punktforespurnad.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokaliser den første nøkkelen som er større enn eller lik målet, og gå vidare bakover.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Grensesnittskildring

- `DEFAULT_RESTART_INTERVAL`: standardkonstant for intervall mellom startpunkt
- `BlockBuilder`: blokkbyggjar, tilbyr `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: nullkopiert berre-lesevising basert på serialiserte byte, tilbyr `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: to-vegs markør, tilbyr `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: reknar ut lengda på den lengste felles prefiksen mellom to bytesnitt med vektorinstruksjonar
- `Error`: feilenummerering som blir returnert ved feil i bygging og validering, implementerer `Display` og `core::error::Error`
