# flat_ht

Knjižnica ravnih hash-tablica s vektorskom detekcijom za operatore hash-povezivanja, hash-agregacije i uklanjanja duplikata u bazama podataka, implementirana isključivo sigurnim Rustom s podrškom za `no_std`. Kroz [fearless_simd](https://crates.io/crates/fearless_simd) paralelno se uspoređuje 16 kontrolnih bajtova u jednoj operaciji, a kombinacija 7-bitnih otisaka i maksimalnog faktora popunjenosti od 87,5 % povećava gustoću pogodaka u predmemoriji.

## Značajke

- Vektorske kontrolne grupe od 16 utora: `match_byte` paralelno filtrira kontrolne bajtove te jednim čitanjem retka predmemorije odbacuje većinu nevaljanih detekcija
- `FlatMultiMap`: ugrađeni povezani popis redaka, popunjenost se prati po pojedinim hash-utorima, naginjanje zbog ponovljenih ključeva ne pokreće bespotrebno povećanje kapaciteta, a prekoračenje gornje granice 32-bitnog indeksa vraća eksplicitnu pogrešku
- `FlatGroupTable`: dodjeljuje kontinuirane guste brojeve grupa za hash-agregaciju i uklanjanje duplikata, podaci ključeva ostaju u vanjskim stupčanim ili memorijskim pulovima bez kopiranja
- Implementacija bez `unsafe` koda, s podrškom za `no_std` uz `alloc`

## Primjer uporabe

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Viševrijedno preslikavanje na izgradbenoj strani hash-povezivanja, s podrškom za ponovljene ključeve i retke s null vrijednostima.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tablica kontinuiranih brojeva grupa za hash-agregaciju i uklanjanje duplikata.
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

## Opis sučelja

- `FlatMultiMap` i `ChainIter`: hash-tablica s viševrijednim povezanim popisom redaka i iteratori povezane strukture, nude `push_many`, `lookup`, `probe`, `probe_batch`, `clear` i `release`
- `FlatGroupTable`: hash-tablica s gustim brojevima grupa, nudi `find`, `find_or_insert` i `clear`
- `match_byte`: vektorska funkcija za usporedbu kontrolnih grupa od 16 bajtova
- `Error`: enumeracija pogrešaka zbog prekoračenja indeksa
