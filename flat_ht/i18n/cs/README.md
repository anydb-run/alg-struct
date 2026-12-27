# flat_ht

Knihovna plochých hashovacích tabulek s vektorovým sondováním pro databázové operátory hashovacího spojení, hashovací agregace a odstraňování duplicit, implementovaná v čistě bezpečném Rustu a podporující `no_std`. Díky [fearless_simd](https://crates.io/crates/fearless_simd) porovnává 16 řídicích bajtů najednou a díky 7bitovým otiskům a maximálnímu faktoru naplnění 87,5 % zvyšuje hustotu zásahů do cache.

## Vlastnosti

- 16slotová vektorová řídicí skupina: `match_byte` paralelně filtruje řídicí bajty, jediné načtení řádku cache dokáže vyloučit naprostou většinu neplatných sondování
- `FlatMultiMap`: vestavěný vložený řetězec řádků, sleduje zatížení podle jednotlivých hashovacích slotů; zkosení způsobené duplicitními klíči nespustí zbytečné zvětšování a překročení 32bitového indexového limitu vrátí explicitní chybu
- `FlatGroupTable`: přiděluje souvislá hustá čísla skupin pro hashovací agregaci a odstraňování duplicit; data klíčů zůstávají v externích sloupcových nebo poolových bufferech bez potřeby kopírování
- Implementace bez jediného `unsafe`, podporuje `no_std` s `alloc`

## Ukázka použití

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Vícehodnotové mapování na straně sestavení hashovacího spojení, podporuje duplicitní klíče a řádky s hodnotou NULL.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabulka souvislých čísel skupin pro hashovací agregaci a odstraňování duplicit.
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

## Popis rozhraní

- `FlatMultiMap` a `ChainIter`: hashovací tabulka s řetězcem vícehodnotových řádků a řetězový iterátor, poskytují `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: hashovací tabulka s hustými čísly skupin, poskytuje `find`, `find_or_insert`, `clear`
- `match_byte`: vektorová funkce pro porovnávání 16bajtové řídicí skupiny
- `Error`: výčet chyb překročení indexového limitu
