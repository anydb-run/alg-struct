# flat_ht

Knjižnica za vektorsko iskanje v ploski hash tabeli, namenjena hash povezovanju, hash agregaciji in operatorjem za odstranjevanje dvojnikov v podatkovnih bazah; izvedena je v povsem varnem Rustu in podpira `no_std`. S pomočjo [fearless_simd](https://crates.io/crates/fearless_simd) vzporedno preveri 16 kontrolnih bajtov naenkrat ter z 7-bitnimi prstnimi odtisi in največjo zasedenostjo 87,5 % izboljša gostoto zadetkov v predpomnilniku.

## Značilnosti

- 16-urni vektorski kontrolni skupki: `match_byte` vzporedno filtrira kontrolne bajte, zato že eno branje vrstice predpomnilnika zavrže večino neveljavnih iskanj
- `FlatMultiMap`: vgrajena veriga vrstic, ki za različne hash reže beleži zasedenost; nakopičenje ponavljajočih se ključev ne sproži nepotrebnega povečanja velikosti, preseganje 32-bitne meje indeksov pa povzroči izrecno napako
- `FlatGroupTable`: za hash agregacijo in odstranjevanje dvojnikov dodeljuje zaporedne, goste številke skupkov, podatki o ključih pa ostanejo v zunanji stolpčni strukturi ali predpomnilniški matriki brez kopiranja
- Izvedba brez `unsafe`, s podporo za `no_std` ter `alloc`

## Primer uporabe

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Na strani izdelave hash povezave ustvari večvredno preslikavo, ki podpira ponavljajoče se ključe in vrstice s praznimi vrednostmi.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabela zaporednih številk skupkov za hash agregacijo in odstranjevanje dvojnikov.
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

## Opis vmesnikov

- `FlatMultiMap` in `ChainIter`: hash tabela z večvredno verigo vrstic ter iteraterji, ki ponujata `push_many`, `lookup`, `probe`, `probe_batch`, `clear` in `release`
- `FlatGroupTable`: hash tabela z gostimi številkami skupkov, ki ponuja `find`, `find_or_insert` in `clear`
- `match_byte`: vektorska funkcija za ujemanje kontrolnih skupkov po 16 bajtih
- `Error`: enumeracija napak zaradi preseganja meje indeksov
