# flat_ht

Fljótt hash-tölutaflið með vektursótt fyrir gagnagrundshashsamsetningar, hashaggreiðingar og tvítektunarreikninga, hreft öryggis-Rust upprunur með stuðningi við `no_std`. Þrýtur [fearless_simd](https://crates.io/crates/fearless_simd) til að samsætja 16 stjórnbyltir samhliða í einu, samhliða 7-bita fingraförum og 87,5% hámarksbyrðunarstuðli til að auka trengd minniskortunar.

## Eiginleikar

- 16-slátta vektorstjórnflokkur: `match_byte` sía stjórnbyltir samhliða, einn minniskortunarlestur útilokar nær öll ógild sækni
- `FlatMultiMap`: innvirkjuð ræðulista, mælir byrðun eftir mismunandi hash-slátum, halli í endurteknum lyklum hvetur ekki óverðandi stækkun, yfir 32-bita vísitöfnum skilgreind villukóði
- `FlatGroupTable`: skilgreindir samfellt þéttar hópnúmer fyrir hashaggreiðingar og tvítektunar, lyklu-gögn sitja í ytri dálka- eða minnisþotu-bufra áþá endurtekningur erþar
- Enginn `unsafe` upprunur, styður `no_std` með `alloc`

## Notkunardæmi

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hashsamsetning (byggingarhlið) fjölverðamapping, styður endurtekna lykla og línum með tómgildum.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hashaggreiðingar og tvítektunar með samfelldum hópnúmerum.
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

## Gáttskýring

- `FlatMultiMap` og `ChainIter`: fjölverða ræðulista hash-tölutaflið og ræðulista-afleiðir, veitir `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: þétt hópnúmer hash-tölutaflið, veitir `find`, `find_or_insert`, `clear`
- `match_byte`: vektursamsætja fall fyrir 16-byta stjórnflokk
- `Error`: villuröð fyrir vísitölum yfir hámarki
