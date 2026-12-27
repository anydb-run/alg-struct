# flat_ht

Базалар өчен хэш-бәйләнеш, хэш-агрегация һәм кабатланмаларны бетерү операторларында векторлы эзләүгә исәпләнгән яссы хэш-таблица китапханәсе, тулысынча имин Rust гамәле, `no_std` хупланыла. [fearless_simd](https://crates.io/crates/fearless_simd) аша берьюлы 16 контроль байтны параллель яраштыра, 7 битле имза белән берлектә 87.5% максималь тулылану коэффициенты кэш эләгү тыгызлыгын арттыра.

## Мөмкинлекләр

- 16 урынлы векторлы контроль төркемнәре: `match_byte` контроль байтларны параллель фильтрлый, бер кэш юлын уку белән үк гамәлдә булмаган эзләүләрнең күпчелеген читкә ташлый
- `FlatMultiMap`: эчке рәт-бәйләнешле исемлек урнаштырылган; төрле хэш урыннары буенча тулылану исәпләнә, кабатланган ачкычлар авырлыгы мәгънәсез киңәйтүгә китерми, ә 32 битле индекс чиген узу очрагында ачык хата кайтара
- `FlatGroupTable`: хэш-агрегация һәм кабатланмаларны бетерү өчен өзлексез тыгыз төркем номерларын бүлеп бирә, ачкыч мәгълүматлары исә күчерелмичә тышкы баганалы форматта яки хәтер пулы буферында кала
- бер генә `unsafe` өлеше дә юк, `no_std` белән бергә `alloc` режимын да хуплый

## Куллану мисалы

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Хэш-бәйләнешнең төзү ягында кабатланган ачкычларны һәм буш юлларны хуплаучы күпкыйммәтле чагыштыру.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Хэш-агрегация һәм кабатланмаларны бетерү өчен өзлексез төркем номерлары таблицасы.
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

## Интерфейслар аңлатмасы

- `FlatMultiMap` һәм `ChainIter`: күпкыйммәтле рәт-бәйләнешле хэш-таблица һәм бәйләнешле итератор; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` ысулларын тәкъдим итә
- `FlatGroupTable`: тыгыз төркем номерлары хэш-таблицасы; `find`, `find_or_insert`, `clear` ысулларын тәкъдим итә
- `match_byte`: 16 байтлы контроль төркемнәрен векторлы чагыштыру функциясе
- `Error`: индекс чиген узу хатасы перечислениесе
