# flat_ht

Bibliotekë e tabelës së rrafshët me hashe që përdor zbulim vektorial, e destinuar për operatorët e lidhjes me hashe, agregimit me hashe dhe heqjes së duplikatave në baza të dhënash; e implementuar plotësisht në Rust të sigurt dhe me mbështetje për `no_std`. Duke shfrytëzuar [fearless_simd](https://crates.io/crates/fearless_simd) për të përputhur paralelisht 16 byte kontrolli njëherësh, në kombinim me gjurmë 7-bitëshe dhe faktor maksimal ngarkeseje 87.5%, rrit dendësinë e goditjeve në keshë.

## Karakteristikat

- Grup kontrolli vektorial me 16 vende: `match_byte` i filtron paralelisht byte-t e kontrollit, duke lejuar përjashtimin e shumicës së provimeve të pavlefshme me një lexim të vetëm rreshti të keshës
- `FlatMultiMap`: listë e integruar rreshash të lidhur, që numëron ngarkesën sipas vendeve të ndryshme të hashej; pjerrësia e çelësave të përsëritur nuk shkakton zgjerime të panevojshme dhe, kur tejkalohet kufiri 32-bitësh i indeksimit, kthen një gabim të qartë
- `FlatGroupTable`: cakton numra grupesh të vazhdueshëm e të dendur për agregimin me hashe dhe heqjen e duplikatave, ndërsa të dhënat e çelësave mbeten në kolonat e jashtme ose në tamponët e pellgut të memorisë, pa nevojë për kopjim
- Implementim zero `unsafe`, me mbështetje për `no_std` dhe `alloc`

## Shembull përdorimi

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hartë me vlera të shumta për anën ndërtuese të lidhjes me hashe, që mbështet çelësat e përsëritur dhe rreshtat me vlera të zbrazëta.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabelë me numra grupesh të vazhdueshëm për agregimin me hashe dhe heqjen e duplikatave.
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

## Përshkrimi i ndërfaqes

- `FlatMultiMap` dhe `ChainIter`: tabelë hashe me listë të rreshtave të lidhur me vlera të shumta dhe iterues vargu, që ofron `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tabelë hashe me numra grupesh të dendur, që ofron `find`, `find_or_insert`, `clear`
- `match_byte`: funksion vektorial për krahasimin e grupeve të kontrollit me 16 byte
- `Error`: enumerim i gabimeve për tejkalimin e kufirit të indeksimit
