# eliasfano

Kompakte Elias-Fano-Bibliothek für die Kodierung und Dekodierung monoton nicht abnehmender `u64`-Sequenzen, unterstützt `no_std` sowie Zero-Copy-Borrow-Views und beschleunigt mittels [fearless_simd](https://crates.io/crates/fearless_simd) die Stapelverarbeitung der Aufteilung und Wiederherstellung von niedrigen und hohen Bits.

Geeignet für speichersensitive geordnete Ganzzahlsequenzen wie SST-Blockverschiebungsindizes und invertierte Listen.

${ ./bench.md }

## Funktionen

- Kombination aus einem bitkompakten Array niedriger Bits und einer unär kodierten Bit-Map der hohen Bits für eine Speicherung nahe der informationstheoretischen Untergrenze
- Regelmäßiges Sampling eines `select1`-Index ermöglicht zufälligen Zugriff in konstanter Zeit sowie schnelle Nachfolgersonden
- Das Serialisierungsformat enthält eine Signatur und eine Versionsprüfung; während der Dekodierung werden Länge, Füllbits, Sampling-Indizes, Überlaufgrenzen und Monotonie streng überprüft
- Stellt `EliasFanoRef` bereit, mit dem sich serialisierte Bytes direkt ausleihen lassen, ohne zusätzliche Speicherzuweisung oder Ausrichtungsanforderungen
- Reine, sichere Rust-Implementierung ohne `unsafe`

## Anwendungsbeispiel

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Eine monoton nicht abnehmende Verschiebungssequenz erstellen, beispielsweise für SST-Blockpositionen oder invertierte Listen.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Zufälliger Zugriff und Nachfolgersonden.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Stapelweiser zufälliger Zugriff.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Direkte Erstellung einer Zero-Copy-View aus serialisierten Bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Schnittstellenbeschreibung

- `EliasFano`: Kodierungs- und Dekodierungsstruktur mit eigenem Speicher, die `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` und `bits_per_entry` bereitstellt.
- `EliasFanoRef`: Zero-Copy-Lese-View, die auf serialisierten Bytes oder einem `EliasFano` basiert und `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` und `max_val` bereitstellt.
- `Iter`: Iterator, der alle Werte der Reihe nach durchläuft und `Iterator` sowie `ExactSizeIterator` implementiert.
- `Error`: Fehlerenum, das bei Kodierungs- oder Prüfungsfehlern zurückgegeben wird und `Display` sowie `core::error::Error` implementiert.
