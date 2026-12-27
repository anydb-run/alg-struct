# flat_ht

Biblioteka ravne heš-tablice s vektorskim probom za operatore heš-konekcije, heš-agregacije i de-duplikacije u bazi podataka, implementirana u čistom sigurnom Rustu s podrškom za `no_std`. Koristeći [fearless_simd](https://crates.io/crates/fearless_simd), paralelno upoređuje 16 kontrolnih bajtova odjednom, dok 7-bitni otisak i maksimalni faktor opterećenja od 87.5% povećavaju gustinu pogotka keša.

## Funkcionalnosti

- Vektorska kontrolna grupa od 16 slotova: `match_byte` paralelno filtrira kontrolne bajtove, većina nevažećih proba eliminiše se jednim čitanjem keš-linije
- `FlatMultiMap`: ugrađena vezana lista redova, opterećenje se prati po različitim heš-slotovima, asimetrija ponovljenih ključeva ne izaziva bespotrebnu ekspanziju, prekoračenje 32-bitnog limita indeksi vraća eksplicitnu grešku
- `FlatGroupTable`: dodeljuje kontinualne guste grupne oznake za heš-agregaciju i de-duplikaciju, podaci ključeva ostaju u spoljašnjim kolonarnim ili memorijskim pool bufferima bez kopiranja
- Implementacija bez ijednog `unsafe` koda, podrška za `no_std` uz `alloc`

## Demonstracija korišćenja

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Višestruka mapa na izgradbenoj strani heš-konekcije, podržava ponovljene ključeve i redove sa nil vrednostima.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabela kontinualnih grupa za heš-agregaciju i de-duplikaciju.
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

## Opis interfejsa

- `FlatMultiMap` i `ChainIter`: heš-tabela višestrukog vezanog lista redova i lančani iterator, pruža `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: heš-tabela gustih grupa, pruža `find`, `find_or_insert`, `clear`
- `match_byte`: vektorska funkcija podudaranja 16-bajtne kontrolne grupe
- `Error`: enumeracija grešaka za prekoračenje limita indeksi
