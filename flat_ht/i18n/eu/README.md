# flat_ht

Datu-baseetako hash-konexio, hash-agregazio eta desduplicazio operadoreetarako, proba-bektoreetan oinarritutako hash-taula lauaren libururutegia; Rust seguru garbiak gauzatuta eta `no_std` babestuta. [fearless_simd](https://crates.io/crates/fearless_simd) baliatuz, 16 kontrol-byte aldi berean parekatzen ditu, 7 biteko hatzmarka eta %87,5eko gehieneko betetze-faktorearekin cache-trebetasuna handitzeko.

## Ezaugarriak

- 16 kateko bektore-kontrol-taldea: `match_byte` funtzioak kontrol-byteak aldi berean iragazten ditu, cache-lerroko irakurketa bakar batez detekzio baliogabeen gehiengoa bazter daiteke
- `FlatMultiMap`: barruan lerro-kate integratua du; hash-kate bakoitzaren betetze-maila zenbatzen du, giltza errepikakorren desorekak ez du handitze baliogabea eragiten, eta 32 biteko indize-muga gaindituz gero errorea itzultzen du
- `FlatGroupTable`: hash-agregaziorako eta desduplicaziorako talde-zenbaki jarraitu eta trinkoak esleitzen ditu; giltzen datuak kanpoko zutabe-formatako edo memoria-poolko buferretan geratzen dira, kopiatu beharrik gabe
- `unsafe` erabiliz gabe gauzatuta, eta `no_std` nahiz `alloc` babestuta

## Erabilera-adibidea

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash-konexioaren eraikuntza-aldian balio-anitzeko mapak; giltza errepikakorrei eta balio hutseko lerroei eusten die.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash-agregaziorako eta desduplicaziorako talde-zenbaki jarraituen taula.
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

## Interfazeen deskribapena

- `FlatMultiMap` eta `ChainIter`: balio-anitzeko lerro-kateko hash-taula eta iteratzaile kateatuak; `push_many`, `lookup`, `probe`, `probe_batch`, `clear` eta `release` eskaintzen dituzte
- `FlatGroupTable`: talde-zenbaki trinkoko hash-taula; `find`, `find_or_insert` eta `clear` eskaintzen ditu
- `match_byte`: 16 byteko kontrol-taldeetako bektoreen parekatze-funtzioa
- `Error`: indize-muga gainditzearen errorea adierazten duen enumerazioa
