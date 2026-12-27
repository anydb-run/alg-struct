# flat_ht

Et vektorprobert flat hashtabellbibliotek for hash-join, hash-aggregering og deduplisering i databaser, implementert i ren, sikker Rust med `no_std`-støtte. Bruker [fearless_simd](https://crates.io/crates/fearless_simd) for å parallelt matche 16 kontrollbytes i én operasjon, og kombinerer 7-biters fingeravtrykk med en maksimal belastningsfaktor på 87,5 % for å øke hurtigbuffer-trefferdensiteten.

## Egenskaper

- 16-sporers vektorstyringsgrupper: `match_byte` filtrerer kontrollbytes parallelt, og de fleste ugyldige oppslag kan utelukkes med ett enkelt les av hurtigbuffer-rad
- `FlatMultiMap`: innebygd innledd radlenke, last målt per hasjspor; skjevhet i dupliserte nøkler utløser ikke unødvendig utvidelse, og overskridelse av 32-biters indeksgrensen returnerer en eksplicit feil
- `FlatGroupTable`: tildeler sammenhengende, tette gruppenumre for hash-aggregering og deduplisering; nøkkeldata beholdes i eksterne kolonnebaserte eller minnepoolbufferer uten kopiering
- Null `unsafe`-implementering, støtter `no_std` med `alloc`

## Brukseksempel

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Flerverdighetskartlegging på bygger-siden av hash-join, med støtte for dupliserte nøkler og nullrader.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabell med sammenhengende gruppenumre for hash-aggregering og deduplisering.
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

## Grensesnittbeskrivelse

- `FlatMultiMap` og `ChainIter`: hashtabell med flerverdige radlenker og kjede-iteratorer; tilbyr `push_many`, `lookup`, `probe`, `probe_batch`, `clear` og `release`
- `FlatGroupTable`: hashtabell med tette gruppenumre; tilbyr `find`, `find_or_insert` og `clear`
- `match_byte`: vektorfunksjon for matching av 16-byttede kontrollgrupper
- `Error`: enum for indeksoverskridelsesfeil
