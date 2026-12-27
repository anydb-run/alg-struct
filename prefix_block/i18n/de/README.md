# prefix_block

Deterministische Codec-Bibliothek für geordnete Blöcke mit prefix-incrementalen Restart-Punkten, unterstützt `no_std` und Zero-Copy-Borrowed-Views.

Verwendet [eliasfano](https://crates.io/crates/eliasfano) zum kompakten Indexieren der Byte-Offsets der Restart-Punkte und [fearless_simd](https://crates.io/crates/fearless_simd) zur vektorisierten Berechnung der gemeinsamen Präfixlängen benachbarter Schlüssel; geeignet für SST-Datenblöcke und kompakte Objekt-Metadatenblöcke.

${ ./bench.md }

## Funktionen

- Stellt strikt sicher, dass geschriebene Schlüssel in Byte-Reihenfolge monoton steigend sind; lehnt doppelte oder unsortierte Schlüssel ab.
- Speichert vollständige Schlüssel und prefix-incrementale Suffixe im Abstand des Restart-Intervalls; reduziert den Overhead wiederholter Präfixe durch variable Ganzzahlencodierung.
- Kodiert die Byte-Offsets der Restart-Punkte mit Elias-Fano; die Decodierungsseite nutzt eine Zero-Copy-Sicht zur binären Suche.
- Verfügt am Ende über Magiezahl, Versionsnummer, reservierte Flags und Längenprüfung; gibt bei abgeschnittenen, beschädigten oder ungültig formatierten Eingaben einen Fehler zurück, ohne einen Absturz auszulösen.
- `get` führt die Suche ohne Heap-Allokation durch und gibt einen geliehenen Wert-Slice zurück; ein bidirektionaler Cursor unterstützt das Durchlaufen in Vorwärts- und Rückwärtsrichtung.
- Reine, sichere Rust-Implementierung, null `unsafe`.

## Nutzungsbeispiel

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Schreibt Multi-Tenant-Objektschlüssel in strikt steigender Byte-Reihenfolge.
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

  // Zero-Copy-Validierung und Durchführung eines Punktzugriffs.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Gehe zum ersten Schlüssel, der dem Ziel entspricht oder darüber liegt, und iteriere in Vorwärtsrichtung.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Schnittstellenbeschreibung

- `DEFAULT_RESTART_INTERVAL`: Konstante für das Standard-Restart-Intervall.
- `BlockBuilder`: Block-Builder, bietet `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`.
- `BlockRef`: Zero-Copy-Leseansicht auf serialisierte Bytes, bietet `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`.
- `Cursor`: Bidirektionaler Cursor, bietet `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`.
- `common_prefix_len`: Berechnet mittels Vektoreinheiten die Länge des längsten gemeinsamen Präfixes zweier Byte-Arrays.
- `Error`: Fehler-Enum, das bei fehlgeschlagenem Build oder bei Validierungsfehlern zurückgegeben wird; implementiert `Display` und `core::error::Error`.
