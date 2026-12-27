# flat_ht

Andmebaasi hashtühenduste, hashtagregatsioonide ja duplikaatide eemaldamise operaatoritele mõeldud vektorpõhise avastusega lamehashtitabelite raamatukogu. Puhtalt ohutu Rusti rakendus `no_std`-toega. [fearless_simd](https://crates.io/crates/fearless_simd) abil võrdleb korraga paralleelselt 16 kontrollibaiti ning 7-bitiste sõrmejälgede ja 87,5% maksimaalse koormusteguriga suurendab vahemälu tabamiste tihedust.

## Omadused

- 16-sleediline vektorpõhine kontrolligrupp: `match_byte` filtreerib paralleelselt kontrollibaite, ühe vahemälu rea lugemisega on võimalik kõrvaldada enamik kehtimatutest avastustest
- `FlatMultiMap`: sisseehitatud sissepõimitatud ridade ahel, loendab koormust eri hasht-sleedide kaupa; korduvate võtmete kallutatus ei käivita mõttetut mahuplaani suurendamist, üle 32-bitise indeksi piiri tagastatakse selge viga
- `FlatGroupTable`: eraldab hashtagregatsioonile ja duplikaatide eemaldamisele järjestikused tihedad rühmanumbrid; võtmeandmed jäävad välisesse veergstruktuuri või mälupuhvrisse, kopeerimine pole vajalik
- Ohutu rakendus ilma `unsafe`-ta, toetab `no_std` koos `alloc`-iga

## Kasutusnäide

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hashtühenduse ehituspoole mitme väärtusega kaardistus, toetab korduvaid võtmeid ja tühje ridu.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hashtagregatsiooni ja duplikaatide eemaldamise järjestikuste rühmanumbrite tabel.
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

## Liidese kirjeldus

- `FlatMultiMap` ja `ChainIter`: mitme väärtusega ridade ahelaga hashtitabel ning ahela-iteraator; pakub funktsioone `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tihedate rühmanumbritega hashtitabel; pakub funktsioone `find`, `find_or_insert`, `clear`
- `match_byte`: 16-baidine vektorpõhine kontrolligrupi võrdlusfunktsioon
- `Error`: indeksi piirist ületamist näitav veaenumeraator
