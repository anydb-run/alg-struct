# flat_ht

Bibliotek med flade, vektoriserede hashtabeller til hash-join, hash-aggregering og deduplikationsoperatorer i databaser, implementeret udelukkende i sikker Rust med understøttelse af `no_std`. Bruger [fearless_simd](https://crates.io/crates/fearless_simd) til at matche 16 kontrolbytes parallelt ad gangen, kombineret med 7-bit fingeraftryk og en maksimal belastningsfaktor på 87,5 % for at øge tætheden af cache-træf.

## Funktioner

- Vektorkontrolgrupper på 16 slots: `match_byte` filtrerer kontrolbytes parallelt, så langt de fleste ugyldige søgninger kan udelukkes med én enkelt cache-line-læsning
- `FlatMultiMap`: Indbygget, indlejret kædet liste over rækker; belastning registreres pr. hashtabelplads. Skævhed fra gentagne nøgler udløser ikke unødvendig udvidelse, og overskridelse af grænsen for 32-bit-indeks returnerer en eksplicit fejl
- `FlatGroupTable`: Tildeler sammenhængende, tætte gruppenumre til hash-aggregering og deduplikation, mens nøgledataene forbliver i eksterne kolonnebaserede eller hukommelsespulje-buffere uden behov for kopiering
- Implementeret med nul `unsafe` og understøtter `no_std` plus `alloc`

## Brugsdemo

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Flerværdig mapping til bygger-siden af hash-join, med understøttelse af gentagne nøgler og rækker med nullværdier.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabel med sammenhængende gruppenumre til hash-aggregering og deduplikation.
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

## Grænseflade

- `FlatMultiMap` og `ChainIter`: Hashtabel med kædet liste over flerværdige rækker samt kædet iterator; tilbyder `push_many`, `lookup`, `probe`, `probe_batch`, `clear` og `release`
- `FlatGroupTable`: Hashtabel med tætte gruppenumre; tilbyder `find`, `find_or_insert` og `clear`
- `match_byte`: Vektoriseret matchningsfunktion for 16-byte kontrolgrupper
- `Error`: Fejl-enum for overskridelse af indeksgrænsen
