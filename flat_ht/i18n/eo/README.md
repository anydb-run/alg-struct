# flat_ht

Vektorprobea plata hashtabelo-biblioteko por datumbazaj hasĝoj, has-agregado kaj deduplikaj operatoroj; plene sekura Rust-implmento subtenanta `no_std`. Per [fearless_simd](https://crates.io/crates/fearless_simd), unufoje paralele komparas 16 kontrolbajtojn; kun 7-bita fingrospuro kaj maksimuma ŝarĝofaktoro de 87,5%, plialtigas la densecon de kajo-trefoj.

## Karakterizaĵoj

- 16-spa vektora kontrolgrupo: `match_byte` paralele filtras kontrolbajtojn; per unu legado de kajo-linio oni povas ekskludi la grandan plimulton de nevalidaj provoj
- `FlatMultiMap`: enkonstruita enlanda linĉeno; la ŝarĝo estas kalkulata laŭ diversaj has-spacoj; ŝarĝa maldekstreco pro ripetaj ŝlosiloj ne kaŭzas senutilajn pligrandigojn; superado de la 32-bita indica limo rezultigas eksplisan eraron
- `FlatGroupTable`: asignas kontinuajn, densajn grupnumerojn por has-agregado kaj deduplikado; la ŝlosilaj datumoj restas en ekstera kolumna aŭ memora bufero sen bezono de kopiado
- Implento kun nula `unsafe`; subtenas `no_std` plus `alloc`

## Uzodemonstrado

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Konstruflanko de hasĝoĝo: plurvalora mapo subtenanta ripetajn ŝlosilojn kaj vakuajn vicojn.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabelo de kontinuaj grupnumeroj por has-agregado kaj deduplikado.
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

## Interfaca priskribo

- `FlatMultiMap` kaj `ChainIter`: plurvalora linĉena hashtabelo kaj linĉena iterilo; disponigas `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: hashtabelo kun densaj grupnumeroj; disponigas `find`, `find_or_insert`, `clear`
- `match_byte`: vektora kampa funkcio por 16-bajtaj kontrolgrupoj
- `Error`：enumo de eraro de indico transiranta la limon
