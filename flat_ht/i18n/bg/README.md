# flat_ht

Библиотека за плоска хеш таблица с векторизирано пробване, насочена към оператори за хеш съединение, хеш агрегиране и елиминиране на дубликати в бази от данни, изцяло в safe Rust с поддръжка на `no_std`. Чрез [fearless_simd](https://crates.io/crates/fearless_simd) паралелно съпоставя 16 контролни байта наведнъж, като комбинира 7-битови отпечатъци и максимален коефициент на зареждане от 87,5 % за повишена плътност на попаданията в кеша.

## Характеристики

- Векторна група от 16 слота за управление: `match_byte` паралелно филтрира управляващите байтове, с едно зареждане на кешова линия отстранява преобладаващата част от невалидните опити за търсене
- `FlatMultiMap`: вградена вложена верига от редове, отчита натоварването по различни хеш-слотове; претоварване поради повтарящи се ключове не задейства безсмислено разширяване, при превишаване на 32-битовия максимум на индекса връща явна грешка
- `FlatGroupTable`: разпределя непрекъснати плътни номера на групи за хеш-агрегация и отстраняване на дубликати, данните на ключовете остават във външен колонообразен или пулов буфер за памет, без да се копират
- Реализация с нула `unsafe`, поддържа `no_std` плюс `alloc`

## Пример за употреба

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Мултистойностна мап за изграждането на хеш-свързване, поддържа повтарящи се ключове и редове с NULL стойности.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Таблица с непрекъснати номера на групи за хеш-агрегация и отстраняване на дубликати.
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

## Описание на интерфейса

- `FlatMultiMap` и `ChainIter`: хеш-таблица с верига от редове с много стойности и верижен итератор, осигуряващи `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: хеш-таблица с плътни номера на групи, осигуряваща `find`, `find_or_insert`, `clear`
- `match_byte`: функция за векторно съвпадение на управляваща група от 16 байта
- `Error`: перечислителен тип за грешка при превишаване на индекса
