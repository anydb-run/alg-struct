# flat_ht

Векторна бібліотека плоских хеш-таблиць із векторним зондуванням для операторів хеш-з'єднання, хеш-агрегації та видалення дублікатів у базі даних; реалізована на безпечному Rust із підтримкою `no_std`. За допомогою [fearless_simd](https://crates.io/crates/fearless_simd) виконує паралельне зіставлення 16 контрольових байтів за один прохід; поєднання 7-бітового відбитка та максимального коефіцієнта заповненості 87,5 % підвищує густину попадань у кеші.

## Особливості

- 16-слотові векторні контрольні групи: `match_byte` паралельно фільтрує контрольові байти, і одне читання кеш-рядка виключає абсолютну більшість хибних зондувань
- `FlatMultiMap`: вбудована вміщена ланцюгова структура рядків; навантаження облікується за різними хеш-слотами, скошеність за дублювальними ключами не спричиняє марного розширення, перевищення обмеження 32-бітового індексу повертає явну помилку
- `FlatGroupTable`: призначає послідовні щільні номери груп для хеш-агрегації та видалення дублікатів, дані ключів залишаються в зовнішніх стовпцевих або буферах пула пам'яті без копіювання
- Реалізація без `unsafe`, підтримка `no_std` разом з `alloc`

## Приклад використання

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Багатозначне зображення для побудови хеш-з'єднання; підтримує дублювальні ключі та рядки зі значенням NULL.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Таблиця послідовних номерів груп для хеш-агрегації та видалення дублікатів.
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

## Опис інтерфейсу

- `FlatMultiMap` та `ChainIter`: хеш-таблиця з ланцюгами багатозначних рядків і ланцюговий ітератор, що надають `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: хеш-таблиця з щільними номерами груп, що надає `find`, `find_or_insert`, `clear`
- `match_byte`: векторна функція зіставлення контрольної групи на 16 байтів
- `Error`: перелік помилок за перевищення індексу
