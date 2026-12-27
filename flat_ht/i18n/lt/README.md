# flat_ht

Plokštosios hash lentelės su vektorine paieška biblioteka, skirta duomenų bazių hash sujungimo, hash agregavimo ir deduplikacijos operatoriams. Grynai saugus Rust įgyvendinimas, palaikantis `no_std`. Naudojant [fearless_simd](https://crates.io/crates/fearless_simd) vienu žingsniu paraleliai atpažįstami 16 kontrolinių baitų; derinant 7-bitinį pirštą ir 87,5 % didžiausią apkrovos koeficientą, didėja talpyklos pasiekimo tankumas.

## Savybės

- 16 vietų vektorinė kontrolinė grupė: `match_byte` paraleliai filtruoja kontrolinius baitus, vienu talpyklos eilutės skaitymu atmetama didžioji dalis netikslų paieškų
- `FlatMultiMap`: įterpta eilučių grandinė, apkrova skaičiuojama pagal skirtingas hash vietas; pasikartojančių raktų asimetrija neprovokuoja beprasmio plėtimo, viršijus 32 bitų indeksų ribą grąžinama aiški klaida
- `FlatGroupTable`: hash agregavimui ir deduplikacijai priskiriami nuoseklūs tankūs grupės numeriai, raktų duomenys lieka išoriniuose stulpelinuose ar atminties base duomenyse be kopijavimo
- Įgyvendintas be jokio `unsafe`, palaiko `no_std` ir `alloc`

## Naudojimo pavyzdys

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash sujungimo statymo pusės daugreikšnių atvaizdavimas; palaiko pasikartojančius rakto duomenis ir tuščias eilutes.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash agregavimo ir deduplikacijos nuoseklių grupės numerių lentelė.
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

## Sąsajos aprašymas

- `FlatMultiMap` ir `ChainIter`: daugreikšnių eilučių grandinės hash lentelė ir grandininis iteratorius, teikia `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tankių grupės numerių hash lentelė, teikia `find`, `find_or_insert`, `clear`
- `match_byte`: 16 baitų kontrolinės grupės vektorinio atpažinimo funkcija
- `Error`: indekso peržengimo klaidų sąrašas
