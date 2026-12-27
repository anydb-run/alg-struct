# flat_ht

'n Vektorsonder-platte-hashtabel-bibliotheek vir databasise se hasj-koppelings-, hasj-aggregasie- en ontdubbelingsoperatore, volledig veilig in Rust opgestel wat `no_std` ondersteun. Met [fearless_simd](https://crates.io/crates/fearless_simd) word 16 beheerbytes in een keer parallel gematch; 7-bis-vingerafdrukke en 'n maksimum belastingfaktor van 87.5% verbeter kashersentreffingsdigtheid.

## Kenmerke

- 16-spoorvektorbeheergroepe: `match_byte` filter beheerbytes parallel, sodat die oorgrote meerderheid ongeldige ondersoeke met een kaskryplees uitgeskakel kan word
- `FlatMultiMap`: 'n ingeboude ingebedde ry-lys wat belasting per hasjspoor tel; herhalende sleutelverdigting veroorsaak geen sinnelose uitbreiding nie, en as die 32-bis-indekslimiet oorskry word, word 'n eksplisiete fout teruggegee
- `FlatGroupTable`: ken aaneenlopende digte groepnommers toe vir hasj-aggregasie en ontdubbeling; sleuteldata bly in eksterne kolomvorm- of geheuepoelbuffers sonder om gekopieer te word
- 'n Implementering sonder enige `unsafe`, met ondersteuning vir `no_std` plus `alloc`

## Gebruiksdemonstrasie

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Bou 'n meerwaardige afbeelding aan die hasj-koppelingsboukant, met ondersteuning vir herhalende sleutels en ry's met leë waardes.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // 'n Tabel met aaneenlopende groepnommers vir hasj-aggregasie en ontdubbeling.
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

## Koppelvlakbeskrywing

- `FlatMultiMap` en `ChainIter`: 'n meerwaardige ry-lys-hashtabel en kettingiterator wat `push_many`, `lookup`, `probe`, `probe_batch`, `clear` en `release` verskaf
- `FlatGroupTable`: 'n digte groepnommer-hashtabel wat `find`, `find_or_insert` en `clear` verskaf
- `match_byte`: 'n vektorfunksie om 16 beheerbytes te match
- `Error`: Fout-opsomming vir indeksoorskryding
