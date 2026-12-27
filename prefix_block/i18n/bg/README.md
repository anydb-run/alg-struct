# prefix_block

Библиотека за кодиране и декодиране на детерминирани сортирани блокове с точки за рестартиране и префиксни делти, поддържаща `no_std` и виждания без копиране.

Използва [eliasfano](https://crates.io/crates/eliasfano) за компактно индексиране на байтовите отмествания на точките за рестартиране и [fearless_simd](https://crates.io/crates/fearless_simd) за векторизирано изчисляване на дължината на общия префикс между съседни ключове; подходяща е за блокове с данни SST и компактни блокове с метаданни на обекти.

${ ./bench.md }

## Характеристики

- Изисква записваните ключове да са в строго нарастващ байтов ред; отхвърля дублирани или несортирани ключове.
- На всеки интервал за рестартиране съхранява пълния ключ и префиксно-инкременталния суфикс, като в комбинация с кодиране на променливо-дължини цели числа намалява разхода за повтарящи се префикси.
- Използва кодиране Elias-Fano за байтовите отмествания на точките за рестартиране; при декодиране се локализира чрез бинарно търсене през виждане без копиране.
- В края има магичен номер, версия, запазени флагове и проверка на дължината; при отсечен, повреден или невалиден вход се връща грешка без да се предизвика срив.
- `get` извършва търсене без аллокации на купчината и връща резен от заемената стойност; предлага двупосочен курсор за последователно и обратно обхождане.
- Изцяло безопасна Rust реализация, без `unsafe`.

## Пример за употреба

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Записване на ключове на обекти от множество наематели в строго нарастващ байтов ред.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Проверка без копиране и изпълнение на точково търсене.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Намиране на първия ключ, по-голям или равен на целта, и последващо обхождане напред.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Описание на интерфейса

- `DEFAULT_RESTART_INTERVAL`: константа за стандартния интервал между точките за рестартиране.
- `BlockBuilder`: конструктор на блокове, предлагащ `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` и `finish_into`.
- `BlockRef`: виждане без копиране, само за четене, базирано на сериализирани байтове, предлагащо `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` и `iter`.
- `Cursor`: двупосочен курсор, предлагащ `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` и `seek_to_last`.
- `common_prefix_len`: изчислява чрез векторни инструкции дължината на най-дългия общ префикс между два резена от байтове.
- `Error`: перечисление на грешки, връщано при неуспех при създаване или проверка, реализиращо `Display` и `core::error::Error`.
