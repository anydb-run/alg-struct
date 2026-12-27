# flat_ht

Pirtûkxaneya tabloya heshê ya rast a lêgerîna kevanî ji bo operatorên girêdana heshê, komkirina heshê û rakirina dubareyan di daneygehan de; pêkanîna Rustê ya bi tevahî ewle û piştgirî ji bo `no_std`. Bi alîkariya [fearless_simd](https://crates.io/crates/fearless_simd), 16 byteên kontrolê di yek carê de bi paralelî têne berawirdkirin; bi nîşanên 7-bitî û faktora herî bilind a barê 87.5%, tîrêjiya rastbûna cacheyê zêde dike.

## Taybetmendî

- Koma kontrolê ya kevanî ya 16 şûnan: `match_byte` byteên kontrolê bi paralelî filtre dike; bi xwendina yek rêza cacheyê, piraniya lêgerînên bêbandor tê derxistin
- `FlatMultiMap`: lîsteya zincîrî ya rêzan a xwe-navborî; barê li gorî şûnên heshê yên cuda tê pîvan, xwarbûna mifteyên dubare neçarî berfirehkirina bêwate nake, û dema ji sînorê indeksa 32-bitî derbas dibe, xeletiyek eşkere vedigere
- `FlatGroupTable`: ji bo komkirina heshê û rakirina dubareyan hejmarên komê yên berdewam û tîqî veqetîne; daneyên mifteyan di tabloyên stûnî yên derveyî an jî di bafêrên depoya bîranînê de dimînin û ne hewce ye ku bên kopîkirin
- Pêkanîna bê `unsafe`, piştgirî ji bo `no_std` û `alloc`

## Nimûneya bikaranînê

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Lîsteya mapeya pir-nirxî ya aliyê avakirina girêdana heshê; mifteyên dubare û rêzên vala piştgirî dike.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabloya hejmarên komê yên berdewam ji bo komkirina heshê û rakirina dubareyan.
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

## Şîroveya navgînan

- `FlatMultiMap` û `ChainIter`: tabloya heshê ya lîsteya zincîrî ya rêzên pir-nirxî û iteratoreke zincîreyî; `push_many`, `lookup`, `probe`, `probe_batch`, `clear` û `release` pêşkêş dikin
- `FlatGroupTable`: tabloya heshê ya hejmarên komê yên tîqî; `find`, `find_or_insert` û `clear` pêşkêş dike
- `match_byte`: fonksiyona berawirdkirina kevanî ya koma kontrolê ya 16 bytean
- `Error`: enumerasyona xeletiyên derbasbûna sînorê indeksê
