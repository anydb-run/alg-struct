# prefix_block

Deterministisk blokk-kodec-bibliotek for forstegsøkning ved gjenopptakspunkter for ordnede nøkler, med støtte for `no_std` og nullkopierte lånte visninger.

Bruker [eliasfano](https://crates.io/crates/eliasfano) til kompakt indeksering av byteoffseten til gjenopptakspunkter og [fearless_simd](https://crates.io/crates/fearless_simd) til vektorisert beregning av lengden på felles forsteg mellom tilstøtende nøkler. Egner seg for SST-datablokker og kompakte metadatablokker for objekter.

${ ./bench.md }

## Funksjoner

- Krever at skrevne nøkler er strengt økende i byteleksisk rekkefølge; dupliserte eller feilordnede nøkler avvises
- Lagrer fullstendige nøkler og forstegsincrementalsuffikser for hvert gjenopptaksintervall, kombinert med variabeltallskoding for å redusere overheaden fra gjentatte forsteg
- Bruker Elias-Fano-koding av byteoffseten til gjenopptakspunkter; avkodingen lokaliserer posisjonen binært via nullkopierte visninger
- Hekken inneholder et magisk tall, versjon, reserverte flagg og lengdekontroll; avkortet, skadet eller ugyldig strukturert inndata returnerer en feil i stedet for å utløse et krasj
- `get` utfører søk uten heap-allokering og returnerer et lånt slices; en dobbeltsidig markør støtter både sekvensiell og omvendt iterasjon
- Ren og sikker Rust-implementasjon, uten `unsafe`

## Brukseksempel

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skriv nøkler for flere leietakere som øker strengt i byteleksisk rekkefølge.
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

  // Utfør nullkopiert validering og punktsøk.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Finn den første nøkkelen som er større enn eller lik målet, og iterer videre.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Grensesnittoversikt

- `DEFAULT_RESTART_INTERVAL`: standardkonstant for avstanden mellom gjenopptakspunkter
- `BlockBuilder`: blokkbygger som tilbyr `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` og `finish_into`
- `BlockRef`: nullkopiert, bare-lese-visning basert på serialiserte bytes, som tilbyr `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` og `iter`
- `Cursor`: dobbeltsidig markør som tilbyr `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` og `seek_to_last`
- `common_prefix_len`: beregner lengden på det lengste felles forsteg mellom to byte-slices ved hjelp av vektorinstruksjoner
- `Error`: feilenummerering som returneres ved feil under bygging eller validering, og som implementerer `Display` og `core::error::Error`
