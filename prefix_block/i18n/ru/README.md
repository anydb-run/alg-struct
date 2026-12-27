# prefix_block

Библиотека кодирования/декодирования упорядоченных блоков с префиксными инкрементами и детерминированными точками перезапуска, поддерживающая `no_std` и заимствованные представления без копирования.

Использует [eliasfano](https://crates.io/crates/eliasfano) для компактного индексирования байтовых смещений точек перезапуска и [fearless_simd](https://crates.io/crates/fearless_simd) для векторизованного вычисления длины общего префикса соседних ключей; подходит для блоков данных SST и компактных блоков метаданных объектов.

${ ./bench.md }

## Возможности

- Строго требует, чтобы записываемые ключи возрастали в байтовом порядке; повторяющиеся или неупорядоченные ключи отклоняются
- Хранит полные ключи и суффиксы с инкрементами префиксов через интервал перезапуска, сочетая кодирование целых чисел переменной длины для снижения накладных расходов на повторяющиеся префиксы
- Использует кодирование Элиаса–Фано для байтовых смещений точек перезапуска; при декодировании выполняется двоичный поиск через представление без копирования
- В хвовой части содержатся магическое число, версия, зарезервированные флаги и проверка длины; при усечённых, повреждённых или некорректно оформленных входных данных возвращается ошибка, а не сбой
- `get` выполняет поиск без выделения памяти в куче и возвращает заимствованный срез значения; предоставляется двунаправленный курсор для последовательного и обратного обхода
- Реализация на чистом безопасном Rust, без `unsafe`

## Пример использования

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Запись ключей объектов нескольких арендаторов, строго возрастающих в байтовом порядке.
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

  // Проверка без копирования и выполнение точечного поиска.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Поиск первого ключа, большего или равного целевому, и обход вперёд.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Описание интерфейса

- `DEFAULT_RESTART_INTERVAL`: константа интервала между точками перезапуска по умолчанию
- `BlockBuilder`: построитель блоков с методами `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: только для чтения представление без копирования на основе сериализованных байтов с методами `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: двунаправленный курсор с методами `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: вычисляет длину наибольшего общего префикса двух срезов байтов с использованием векторных инструкций
- `Error`: перечисление ошибок, возвращаемое при сбоях построения и проверки; реализует `Display` и `core::error::Error`
