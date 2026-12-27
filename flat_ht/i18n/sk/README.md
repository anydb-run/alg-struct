# flat_ht

Knižnica vektorovej detekcie s plochou hashovacou tabuľkou určená pre hashovacie spojenia, hashovacie agregácie a operátory odstraňovania duplikátov v databázach; čistá bezpečná implementácia v Ruste s podporou `no_std`. Vďaka [fearless_simd](https://crates.io/crates/fearless_simd) paralelne porovnáva 16 riadiacich bajtov naraz a v kombinácii so 7-bitovým odtlačkom a maximálnou využitosťou 87,5 % zvyšuje hustotu zásahov v vyrovnávacej pamäti.

## Funkcie

- 16-slotové vektorové riadiace skupiny: `match_byte` paralelne filtruje riadiace bajty a jedným načítaním riadka vyrovnávacej pamäti vylúči prevažnú väčšinu neplatných detekcií
- `FlatMultiMap`: integrovaný vložený reťazec riadkov, ktorý sleduje využitie podľa jednotlivých hashovacích slotov; preťaženie opakujúcimi sa kľúčmi nevyvoláva zbytočné zväčšovanie a prekročenie 32-bitového indexového limitu vracia explicitnú chybu
- `FlatGroupTable`: prideluje súvislé a husté čísla skupín pre hashovacie agregácie a odstraňovanie duplikátov; údaje kľúčov zostávajú v externých stĺpcových alebo pamäťových vyrovnávacích búferoch bez potreby kopírovania
- Implementácia bez jediného `unsafe`, podporuje `no_std` spolu s `alloc`

## Ukážka použitia

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Viachodnotové mapovanie na strane zostavovania hashovacieho spojenia; podporuje opakujúce sa kľúče aj riadky s nulovými hodnotami.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabuľka súvislých čísel skupín pre hashovacie agregácie a odstraňovanie duplikátov.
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

## Popis rozhrania

- `FlatMultiMap` a `ChainIter`: hashovacia tabuľka s viachodnotovým reťazcom riadkov a reťazový iterátor; poskytujú metódy `push_many`, `lookup`, `probe`, `probe_batch`, `clear` a `release`
- `FlatGroupTable`: hashovacia tabuľka s hustými číslami skupín; poskytuje metódy `find`, `find_or_insert` a `clear`
- `match_byte`: vektorová funkcia na porovnávanie 16-bajtovej riadiacej skupiny
- `Error`: výčet chýb pri prekročení indexového limitu
