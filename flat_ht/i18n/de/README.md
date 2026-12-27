# flat_ht

Eine flache Hashtabellen-Bibliothek mit Vektorsondierung für Hash-Joins, Hash-Aggregationen und Deduplizierungsoperatoren in Datenbanken, vollständig in sicherem Rust implementiert mit `no_std`-Unterstützung. Mit [fearless_simd](https://crates.io/crates/fearless_simd) werden 16 Steuerbytes in einem Durchgang parallel abgeglichen; 7-Bit-Fingerabdrücke und ein maximaler Belegungsfaktor von 87,5 % steigern die Cache-Trefferdichte.

## Funktionen

- 16-Spur-Vektorsteuergruppe: `match_byte` filtert Steuerbytes parallel – ein einziger Cache-Line-Lesezugriff schließt die überwiegende Mehrheit ungültiger Sondierungen aus
- `FlatMultiMap`: Integrierte eingebettete Zeilenverkettung, die die Belegung nach Hash-Spuren aufteilt; Schiefe Schlüsselverteilung löst keine sinnlosen Erweiterungen aus, bei Überschreitung der 32-Bit-Indexgrenze wird ein expliziter Fehler zurückgegeben
- `FlatGroupTable`: Weist Hash-Aggregation und Deduplizierung fortlaufende, dichte Gruppennummern zu; Schlüsseldaten verbleiben ohne Kopie in externen Spaltenpuffern oder Memory-Pools
- Null `unsafe`-Blöcke, unterstützt `no_std` in Kombination mit `alloc`

## Anwendungsbeispiel

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mehrwertige Zuordnung auf der Aufbauseite eines Hash-Joins, unterstützt wiederholte Schlüssel und Nullwert-Zeilen.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabelle mit fortlaufenden Gruppennummern für Hash-Aggregation und Deduplizierung.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Schnittstellenbeschreibung

- `FlatMultiMap` und `ChainIter`: Mehrwertige Zeilenverkettungs-Hash-Tabelle und Ketten-Iterator, bereitstellen `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: Hash-Tabelle mit dichten Gruppennummern, bietet `find`, `find_or_insert`, `clear`
- `match_byte`: Vektorvergleichsfunktion für 16-Byte-Steuergruppen
- `Error`: Fehleraufzählung für Indexüberschreitung
