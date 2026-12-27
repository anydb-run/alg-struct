# ptr_mph

PtrHash – eine Bibliothek für minimale perfekte Hashing-Funktionen auf statischen Mengen eindeutiger Schlüssel. Unterstützt `no_std` und Zero-Copy-Leihansichten, verwendet [eliasfano](https://crates.io/crates/eliasfano) zur Komprimierung von Überlauf-Ummapungen, stellt über [ihash](https://crates.io/crates/ihash) Hashing für Byte-Schlüssel bereit und beschleunigt mit [fearless_simd](https://crates.io/crates/fearless_simd) die Batch-Hash-Mischung sowie die Berechnung von Leitwerten.

Geeignet für Szenarien wie Wörterbuchindizes, statische Routing-Tabellen und schreibgeschützte Schlüssel-Wert-Snapshots, bei denen niedriger Speicherverbrauch und konstante Zugriffszeiten im Vordergrund stehen.

${ ./bench.md }

## Merkmale

- Einsatz von Leitwerten fester Breite und einer 60/30-Strategie für schief verteilte Buckets, bei der große Buckets bevorzugt platziert und mit begrenzter Cuckoo-Vertreibung kombiniert werden
- Überlaufpositionen werden über [eliasfano](https://crates.io/crates/eliasfano) als monoton nicht fallende Sequenz kodiert und unterstützen Zero-Copy-Leihabfragen
- Während der Erstellung werden doppelte Hashwerte erkannt und die Eingabe abgelehnt, um stille Kollisionen zu vermeiden
- Das Serialisierungsformat enthält eine Zaubersignatur und eine Versionsprüfung; während der Dekodierung werden Kopfzeilenfelder, Längengrenzen und der Wertebereich der Ummapungen streng validiert
- `PtrMphRef` ermöglicht den direkten Zugriff auf serialisierte Bytes, ohne zusätzliche Speicherzuweisung oder Ausrichtungsanforderungen
- Reine, sichere Rust-Implementierung, ganz ohne `unsafe`

## Anwendungsbeispiel

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Aufbau einer minimalen perfekten Hashtabelle auf Basis einer statischen Menge von Zeichenketten-Schlüsseln.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Überprüfung, dass jeder Schlüssel eindeutig auf eine Position im Bereich 0..len abgebildet wird.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD-basierte Batch-Mischung zur Abfrage von Indizes.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Direkte Erstellung einer Zero-Copy-Ansicht aus serialisierten Bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Schnittstellenbeschreibung

- `PtrMph`: Eine minimale perfekte Hashtabelle, die den zugrunde liegenden Speicher verwaltet und `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` sowie `as_ref` bereitstellt
- `PtrMphRef`: Eine Zero-Copy-Lesezugriffsansicht auf serialisierte Bytes oder eine `PtrMph`, die `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` sowie `is_empty` bereitstellt
- `Error`: Eine Fehleraufzählung, die bei Fehlern während der Erstellung oder Dekodierung zurückgegeben wird und `Display` sowie `core::error::Error` implementiert
