# flat_ht

Adatbázisokhoz szánt, hash-csatoláshoz, hash-aggregációhoz és deduplikációs műveletekhez szolgáló vektoros szondázású lapos hash-táblakönyvtár, tisztán biztonságos Rust-megvalósításban, `no_std` támogatással. A [fearless_simd](https://crates.io/crates/fearless_simd) segítségével egyszerre 16 vezérlőbájtot hasonlít össze párhuzamosan, a 7 bites lenyomatok és a 87.5% maximális kihasználtsági tényező pedig növeli a gyorsítótábeli találati sűrűséget.

## Jellemzők

- 16 réses vektoros vezérlőcsoport: a `match_byte` párhuzamosan szűri a vezérlőbájtokat, így egyetlen gyorsítótársor-olvasással a szondázások túlnyomó többsége kizárható
- `FlatMultiMap`: beépített, soron belüli láncolt listát tartalmaz, amely a különböző hash-cellák szerint tartja nyilván a kihasználtságot; ismétlődő kulcsok okozta ferdeség esetén nem indít értelmetlen bővítést, a 32 bites indexkorlát túllépésekor pedig explicit hibát jelez
- `FlatGroupTable`: folyamatos, sűrű csoportazonosítókat rendel a hash-aggregációhoz és a deduplikációhoz, miközben a kulcsadatok másolás nélkül maradnak a külső, oszlopalapú táblában vagy a memóriapufferben
- Null `unsafe`-használatú megvalósítás, `no_std` mellett `alloc` támogatással

## Használati példa

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash-csatolás építőoldali többszörös értékekhez tartozó leképezés, amely kezeli az ismétlődő kulcsokat és az üres sorokat.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash-aggregációhoz és deduplikációhoz szolgáló, folyamatos csoportazonosítókkal ellátott tábla.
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

## Felületi ismertető

- `FlatMultiMap` és `ChainIter`: többszörös értékekhez tartozó, soron belüli láncolt listás hash-tábla és láncolt iterátor; a következő műveleteket biztosítja: `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: sűrű csoportazonosítókat kezelő hash-tábla; a következő műveleteket biztosítja: `find`, `find_or_insert`, `clear`
- `match_byte`: 16 bájtos vezérlőcsoportok vektoros összehasonlító függvénye
- `Error`: az indexkorlát túllépését jelző hibajelölő enum
