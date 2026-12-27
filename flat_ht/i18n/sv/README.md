# flat_ht

En vektoriserad, platt hash-tabell med sökning för hash-joins, hash-aggregation och dedupliceringsoperatorer i databaser. Helt implementerad i säker Rust med stöd för `no_std`. Med hjälp av [fearless_simd](https://crates.io/crates/fearless_simd) matchas 16 kontrollbytes parallellt i varje steg, vilket i kombination med 7-bitarsfingeravtryck och en maximal belastningsfaktor på 87,5 % ökar tätheten av cache-träffar.

## Egenskaper

- Vektoriserade 16-kanals kontrollgrupper: `match_byte` filtrerar kontrollbytes parallellt och kan med en enda cache-räddning eliminera den stora majoriteten av ogiltiga sökningar
- `FlatMultiMap`: Inbyggd länkad liststruktur för rader, belastning spåras per hash-kategori. Fördelning med upprepade nycklar utlöser inte onödig skalning, och om gränsen för 32-bitarsindex överskrids returneras ett explicit fel
- `FlatGroupTable`: Tilldelar kontinuerliga täta gruppnummer för hash-aggregation och deduplicering. Nyckeldata lämnas i externa kolumnbaserade buffertar eller minnespooler utan att behöva kopieras
- Noll `unsafe`, med stöd för `no_std` plus `alloc`

## Användningsexempel

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Flervärdesmappning på bygg-sidan av hash-join, med stöd för upprepade nycklar och rader med nullvärden.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabell med kontinuerliga gruppnummer för hash-aggregation och deduplicering.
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

## Gränssnittsbeskrivning

- `FlatMultiMap` och `ChainIter`: Hash-tabell med länkade listor för flervärdesrader samt kedjeiteratör. Tillhandahåller `push_many`, `lookup`, `probe`, `probe_batch`, `clear` och `release`
- `FlatGroupTable`: Hash-tabell med täta gruppnummer. Tillhandahåller `find`, `find_or_insert` och `clear`
- `match_byte`: Vektoriserad matchningsfunktion för 16-bytes kontrollgrupper
- `Error`: Enum för indexöverskridningsfel
