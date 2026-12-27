# flat_ht

Maktaba ya meza za hashi tambarare za utafutaji wa vekta kwa ajili ya opereta za uunganishaji wa hashi, ukusanyaji wa hashi na kuondoa udoo katika hifadhidata, iliyotekelezwa kwa Rust salama kabisa na inayounga mkono `no_std`. Kwa kutumia [fearless_simd](https://crates.io/crates/fearless_simd), inalinganisha baiti 16 za udhibiti kwa paraleli mara moja, huku ikichanganya vidokezo vya biti 7 na kiwango cha juu cha upakuzi cha 87.5% ili kuongeza msongamano wa mapigano ya kashé.

## Sifa

- Kikundi cha vekta cha sloti 16 za udhibiti: `match_byte` huchuja baiti za udhibiti kwa paraleli, na usomaji mmoja wa mstari wa kashé unatosha kuondoa utafutaji mwingi usiofaa
- `FlatMultiMap`: Ina mnyororo wa mistari iliyojengwa ndani, inahesabu upakuzi kwa kila sloti ya hashi; mteremko wa ufunguo unaojirudia husababishi kuongezeka kwa ukubwa kunakosahau, na inarudisha hitilafu dhahiri ikiwa inazidi kikomo cha fahirisi cha biti 32
- `FlatGroupTable`: Hutoa nambari za vikundi zinazofuatana na zenye msongamano kwa ajili ya ukusanyaji wa hashi na kuondoa udoo, huku data ya ufunguo ikibaki katika safu za nje au vibofu vya kumbukumbu bila kunakiliwa
- Utekelezaji usilotumia `unsafe` hata kidogo, unaounga mkono `no_std` pamoja na `alloc`

## Mfano wa matumizi

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Ramani ya thamani nyingi upande wa ujenzi wa uunganishaji wa hashi, inayounga mkono ufunguo unaojirudia na mistari yenye thamani tupu.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Meza ya nambari za vikundi zinazofuatana kwa ajili ya ukusanyaji wa hashi na kuondoa udoo.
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

## Maelezo ya kiolesura

- `FlatMultiMap` na `ChainIter`: Meza ya hashi yenye mnyororo wa mistari yenye thamani nyingi pamoja na itera ya mnyororo, zinazotoa `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: Meza ya hashi ya nambari za vikundi zenye msongamano, inayotoa `find`, `find_or_insert`, `clear`
- `match_byte`: Funksioni ya utafutaji wa vekta ya kikundi cha baiti 16 za udhibiti
- `Error`: Orodha ya hitilafu za kupindukia kwa fahirisi
