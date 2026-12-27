# flat_ht

Flatt hashtabellbibliotek med vektorprobe for database-hash-join, hash-aggregering og dedupleringsoperatorar, implementert i rein trygg Rust med støtte for `no_std`. Med [fearless_simd](https://crates.io/crates/fearless_simd) kan ein i éin operasjon parallelt finne samsvar for 16 kontrollbyte, og kombinert med 7-bitars fingeravtrykk og 87,5 % maksimal belastningsfaktor aukar tettleiken av cache-treffar.

## Funksjonar

- Kontrollgrupper på 16-vektorslott: `match_byte` filtrerer kontrollbyte parallelt, slik at dei fleste ugyldige oppslag kan sluttast ut med éin lesing av ein cachelinje
- `FlatMultiMap`: innebygd lenkja radliste som tel belastninga for kvar hashslette; skjevfordeling av dupliserte nøklar utløyser ikkje meiningslaus utviding, og overskriding av 32-bitars indeksgrensa gjev ein eksplisitt feil
- `FlatGroupTable`: tildeler kontinuerlege tette gruppenummer for hash-aggregering og deduplering; nøkkeldata ver i eksterne kolonnebufferar eller minnepoolar utan kopiering
- Implementert utan `unsafe`, med støtte for `no_std` pluss `alloc`

## Brukardøme

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Fleirverdig kart for byggesida av hash-join; støttar dupliserte nøklar og nullradar.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Kontinuerleg gruppenummertabell for hash-aggregering og deduplering.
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

## Grensesnitt

- `FlatMultiMap` og `ChainIter`: hashtabell med fleirverdige lenkja radar og lenkja iterator; tilbyr `push_many`, `lookup`, `probe`, `probe_batch`, `clear` og `release`
- `FlatGroupTable`: hashtabell med tette gruppenummer; tilbyr `find`, `find_or_insert` og `clear`
- `match_byte`: vektorfunksjon for å finne samsvar for 16 kontrollbyte
- `Error`: feil-enum for overskriding av indeksgrensa
