# flat_ht

Дерекқорлардағы хэш-қосылу, хэш-жинақтау және қайталануды жою операторлары үшін векторлық іздеуге арналған жазық хэш-кесте кітапханасы; толық қауіпсіз Rust іске асырылымы, `no_std` қолдауы. [fearless_simd](https://crates.io/crates/fearless_simd) арқылы бір рет 16 басқару байтын параллель сәйкестендіріп, 7 биттік анықтама мен 87.5% ең жоғарғы жүктеме коэффициентін қолдану арқылы кэш табылу тығыздығын арттырады.

## Сипаттамалар

- 16 слоттық векторлық басқару тобы: `match_byte` басқару байттарын параллель сүзеді, кэш жолын бір рет оқу арқылы жарамсыз іздеулердің басым бөлігін алып тастауға болады
- `FlatMultiMap`: кіріктірілген жол тізбегі бар; әртүрлі хэш-слоттар бойынша жүктемені есептейді, қайталанатын кілттердің ауытқуы мағынасыз кеңейтуді тудырмайды, 32 биттік индекстік шектен асса нақты қателік қайтарады
- `FlatGroupTable`: хэш-жинақтау мен қайталануды жою үшін үздіксіз тығыз топ нөмірлерін бөледі, кілт деректері сыртқы бағандық немесе жад пулы буферлерінде көшірілместен қалады
- `unsafe` қолданбайтын іске асырылым, `no_std` және `alloc` қолдауы

## Қолдану мысалы

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Хэш-қосылу құру жағындағы көпмәндік карталау; қайталанатын кілттер мен бос жолдарды қолдайды.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Хэш-жинақтау мен қайталануды жою үшін үздіксіз топ нөмірлері кестесі.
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

## Интерфейстерге түсініктеме

- `FlatMultiMap` және `ChainIter`: көпмәндік жол тізбегі бар хэш-кесте мен тізбекті итератор; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` әдістерін ұсынады
- `FlatGroupTable`: тығыз топ нөмірлерінің хэш-кестесі; `find`, `find_or_insert`, `clear` әдістерін ұсынады
- `match_byte`: 16 байттық басқару тобын векторлық сәйкестендіру функциясы
- `Error`: индекс шегінен асу қателік санаты
