# flat_ht

Библиотека плоских хеш-таблиц для векторного поиска в операторах хеш-соединения, хеш-агрегации и дедупликации в СУБД. Реализована на чистом безопасном Rust с поддержкой `no_std`. С помощью [fearless_simd](https://crates.io/crates/fearless_simd) выполняется параллельное сопоставление 16 управляющих байтов за один вызов, а 7-битные отпечатки и максимальная загрузка 87,5 % повышают плотность попаданий в кэш.

## Возможности

- Векторные группы управления на 16 слотов: `match_byte` параллельно отфильтровывает управляющие байты, и одно чтение строки кэша позволяет отбросить подавляющее большинство недействительных попыток поиска
- `FlatMultiMap`: встроенная цепочка строк, загрузка отслеживается по каждому хеш-слоту; перекос из-за повторяющихся ключей не вызывает бессмысленного расширения, а превышение 32-битного предела индекса возвращает явную ошибку
- `FlatGroupTable`: выделяет непрерывные плотные номера групп для хеш-агрегации и дедупликации; данные ключей остаются во внешних колоночных или пуловых буферах без копирования
- Реализация без `unsafe`, поддержка `no_std` + `alloc`

## Пример использования

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Многочисленное отображение на стороне построения хеш-соединения, поддерживает дублирующиеся ключи и строки с пустыми значениями.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Таблица непрерывных номеров групп для хеш-агрегации и дедупликации.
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

## Описание интерфейсов

- `FlatMultiMap` и `ChainIter`: хеш-таблица с цепочкой многозначных строк и итератор по цепочке; предоставляют `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: хеш-таблица с плотными номерами групп; предоставляет `find`, `find_or_insert`, `clear`
- `match_byte`: векторная функция сопоставления 16-байтовых групп управления
- `Error`: перечисление ошибок при превышении предела индекса
