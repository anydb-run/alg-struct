# prefix_block

Deterministische bibliotheek voor codering/decodering van prefix-incrementele geordende blokken met herstartpunten, met ondersteuning voor `no_std` en zero-copy geleende views.

Gebruikt [eliasfano](https://crates.io/crates/eliasfano) om de byte-offsets van herstartpunten compact te indexeren en [fearless_simd](https://crates.io/crates/fearless_simd) om de lengte van de gemeenschappelijke prefix van aangrenzende sleutels vectorieel te berekenen. Geschikt voor SST-datablokken en compacte objectmetadatablokken.

${ ./bench.md }

## Kenmerken

- Vereist strikt dat geschreven sleutels in oplopende bytevolgorde zijn; dubbele of ongeordende sleutels worden geweigerd
- Slaat per herstartinterval de volledige sleutel en het incrementele suffix van de prefix op en combineert dit met variabele-integercodering om de overhead van herhaalde prefixes te verminderen
- Gebruikt Elias-Fano-codering voor de byte-offsets van herstartpunten; de decoderkant lokaliseert deze via binaire zoekopdrachten met een zero-copy view.
- Het einde bevat een magisch getal, versie, gereserveerde vlaggen en een lengtecontrole; bij afgekapte, beschadigde of ongeldige indelingen wordt een fout geretourneerd in plaats van een crash
- `get` zoekt zonder heap-allocatie en retourneert een slice met geleende waarden; biedt een dubbelzijdige cursor voor sequentiële en omgekeerde iteratie
- Puur veilige Rust-implementatie, zonder `unsafe`

## Gebruiksvoorbeeld

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Schrijf multi-tenant object-sleutels die strikt in oplopende bytevolgorde zijn.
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

  // Voer zero-copy-validatie uit en voer een puntzoekopdracht uit.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokaliseer de eerste sleutel die groter is dan of gelijk is aan het doel en iterateer verder.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interfacebeschrijving

- `DEFAULT_RESTART_INTERVAL`: constante voor het standaardinterval tussen herstartpunten
- `BlockBuilder`: bouwer voor blokken, met `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` en `finish_into`
- `BlockRef`: zero-copy read-only view gebaseerd op geserialiseerde bytes, met `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` en `iter`
- `Cursor`: dubbelzijdige cursor, met `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` en `seek_to_last`
- `common_prefix_len`: berekent met vectorinstructies de lengte van de langste gemeenschappelijke prefix tussen twee byteslices
- `Error`: foutenum dat wordt geretourneerd bij mislukken van het bouwen of valideren; implementeert `Display` en `core::error::Error`
