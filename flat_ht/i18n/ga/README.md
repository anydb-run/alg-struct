# flat_ht

Leabharlann thábla hash leathain chuarda veicteoraí do rannpháirteoirí ceangail hash, chomhiomláin hash agus d'athchleamhú in bhunachair shonraí; curtha i bhfeidhm i Rust slán amháin agus tacaíocht do `no_std`. Le [fearless_simd](https://crates.io/crates/fearless_simd), déantar 16 bhait rialaithe a mheaitseáil go comhthráthach in aon chuardaigh amháin; in éineacht le fingreabhail 7 shuíomh agus uasfachtóir lódála 87.5%, méadaítear dlús buailte an taisce.

## Gnéithe

- Grúpa rialaithe veicteora 16 shlot: scagann `match_byte` bait rialaithe go comhthráthach, agus le léamh amháin líne taisce is féidir formhór mór na gcuardacht neamhbhailí a chur as an áireamh.
- `FlatMultiMap`: liosta snáithíneach ionsamhaite; tomhaistear lódáil de réir na bplánaí hash éagsúla, ní spreagfaidh claonadh eochrach arísithe lánúin gan chiall, agus nuair a sháraítear uasteorainn innéacs 32 shuíomh, tugtar earráid shoiléir ar ais.
- `FlatGroupTable`: sainlíonn sé uimhreacha grúpa leanúnacha dlútha do chomhiomlán hash agus do dhí-athchleamhú; fanann sonraí na n-eochair i nglúbachán colúin seachtrach nó i mbaile cuimhne gan iad a chóipeáil.
- Cur i bhfeidhm nialas `unsafe`; tacaíocht do `no_std` in éineacht le `alloc`.

## Léirithe úsáide

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Tábla ilbhluaithe ar thaobh tógála ceangail hash; tacaíonn sé le heochrach arísithe agus le línte luachanna nialaisha.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tábla uimhreacha grúpa leanúnacha do chomhiomlán hash agus dí-athchleamhú.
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

## Míniú ar na comhéadain

- `FlatMultiMap` agus `ChainIter`: tábla hash le liosta snáithíneach línte ilbhluaithe agus iteartóir snáithíneach; cuirimid `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` ar fáil.
- `FlatGroupTable`: tábla hash uimhreacha grúpa dlútha; cuirimid `find`, `find_or_insert`, `clear` ar fáil.
- `match_byte`: feidhm mheaitseála veicteora do ghrúpa rialaithe 16 bhait.
- `Error`: eilímint earráide nuair a sháraítear teorainn an innéacs.
