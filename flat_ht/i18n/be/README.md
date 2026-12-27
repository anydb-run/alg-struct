# flat_ht

Бібліятэка плоскіх хэш-табліц з вектарным пошукам для апэратараў хэш-злучэнняў, хэш-агрегацыі і дублявання ў базе даных, рэалізаваная цалкам на бяспечным Rust з падтрымкой `no_std`. Дзякуючы [fearless_simd](https://crates.io/crates/fearless_simd) адначасова паралельна параўноўваюцца 16 кіруючых байтаў, а 7-бітовыя адбіткі разам з максімальным каэфіцыентам загрузкі 87,5% павялічваюць шчыльнасць трапленняў у кэш.

## Асаблівасці

- 16-слотавае вектарнае кіравальнае група: `match_byte` паралельна адфільтроўвае кіруючыя байты, дазваляючы за адно чытанне радка кэша адкінуць пераважную большасць несапраўдных пошукаў
- `FlatMultiMap`: убудаваны ланцужок устраеных радкоў, падлік загрузкі па розных хэш-слотах; перакошванне праз дублюючыя ключы не выклікае бессэнсоўнага пашырэння, а пры перавышэнні 32-бітовага ліміту індексаў вяртаецца яўная памылка
- `FlatGroupTable`: прызначае бесперапынныя шчыльныя нумары груп для хэш-агрегацыі і дублявання; даныя ключоў застаюцца ў знешнім калонным буферы або пуле памяці без капіравання
- Рэалізацыя без `unsafe`, з падтрымкай `no_std` і `alloc`

## Прыклад выкарыстання

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Шматзначнае адлюстраванне на баку пабудовы хэш-злучэння, з падтрымкай дублюючых ключоў і радкоў з пустымі значэннямі.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Табліца бесперапынных нумароў груп для хэш-агрегацыі і дублявання.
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

## Апісанне інтэрфейсаў

- `FlatMultiMap` і `ChainIter`: хэш-табліца са шматзначным ланцужком радкоў і ланцуговы ітэратар; прапануюць `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: хэш-табліца шчыльных нумароў груп; прапануе `find`, `find_or_insert`, `clear`
- `match_byte`: вектарная функцыя параўнання кіравальнай групы на 16 байтаў
- `Error`: пералік памылак перавышэння ліміту індексаў
