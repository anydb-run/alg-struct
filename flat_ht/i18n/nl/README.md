# flat_ht

Een platte hashtabelbibliotheek met vectorprobing voor database-hashjoins, hash-aggregatie en deduplicatie-operatoren, volledig veilig geïmplementeerd in Rust met `no_std`-ondersteuning. Met [fearless_simd](https://crates.io/crates/fearless_simd) worden in één keer 16 controlebytes parallel gematcht, wat in combinatie met 7-bits fingerprints en een maximale bezettingsgraad van 87,5% de cache-hitdichtheid verhoogt.

## Kenmerken

- 16-slot vectorcontrolegroepen: `match_byte` filtert controlebytes parallel, waardoor de meeste ongeldige probes al na één cache-lijnlezing kunnen worden uitgesloten
- `FlatMultiMap`: ingebouwde gelinkte rijlijst die de bezettingsgraad per hashtabelslot bijhoudt; scheefgroeiing door herhaalde sleutels veroorzaakt geen zinloze uitbreidingen, en het overschrijden van de 32-bits indexlimiet resulteert in een expliciete fout
- `FlatGroupTable`: wijst aaneengesloten dichte groepsnummers toe voor hash-aggregatie en deduplicatie, terwijl de sleutelgegevens in externe kolom- of memory-poolbuffers blijven zonder kopieeroperatie
- Implementatie zonder `unsafe`, ondersteunt `no_std` plus `alloc`

## Gebruiksvoorbeeld

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Multi-value mapping voor de build-kant van een hashjoin, ondersteunt herhaalde sleutels en null-rijen.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabel met aaneengesloten groepsnummers voor hash-aggregatie en deduplicatie.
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

## Interface-overzicht

- `FlatMultiMap` en `ChainIter`: een hashtabel met een gelinkte rijenlijst voor meerdere waarden en een keteniterator, met `push_many`, `lookup`, `probe`, `probe_batch`, `clear` en `release`
- `FlatGroupTable`: een hashtabel met dichte groepsnummers, met `find`, `find_or_insert` en `clear`
- `match_byte`: vectorfunctie voor het matchen van 16-byte controlegroepen
- `Error`: enumeratie voor fouten bij indexlimietoverschrijding
