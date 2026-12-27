# prefix_block

Детермінована бібліотека кодування/декодування впорядкованих блоків із префіксними інкрементами та точками перезапуску, що підтримує `no_std` і позикові подання без копіювання.

Використовує [eliasfano](https://crates.io/crates/eliasfano) для компактного індексування байтових зміщень точок перезапуску та [fearless_simd](https://crates.io/crates/fearless_simd) для векторного обчислення довжини спільного префікса сусідніх ключів; підходить для блоків даних SST і компактних блоків метаданих об’єктів.

${ ./bench.md }

## Особливості

- Строго вимагає, щоб записані ключі зростали за байтовим порядком; повторювані або невпорядковані ключі відхиляються.
- Зберігає повні ключі та суфікси префіксних інкрементів відповідно до інтервалу перезапуску; у поєднанні з кодуванням цілих чисел змінної довжини зменшує накладні витрати на повторювані префікси.
- Використовує кодування Elias-Fano для байтових зміщень точок перезапуску; декодувальна сторона виконує двійкове позиціювання через подання без копіювання.
- Наприкінці містить магічне число, версію, зарезервовані прапорці та перевірку довжини; для урізаних, пошкоджених або некоректно розташованих вхідних даних повертає помилку, не спричиняючи збою.
- `get` виконує пошук без виділення пам’яті в купі та повертає позичений зріз значення; надає двобічний курсор для підтримки послідовного й зворотного обходу.
- Реалізація на чистому безпечному Rust, без жодного `unsafe`.

## Демонстрація використання

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Запис мультитенантних об’єктних ключів, що строго зростають за байтовим порядком.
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

  // Перевірка без копіювання та виконання точкового пошуку.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Знайти перший ключ, що більший за цільовий або дорівнює йому, та продовжити обхід уперед.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Опис інтерфейсу

- `DEFAULT_RESTART_INTERVAL`: константа інтервалу точок перезапуску за замовчуванням.
- `BlockBuilder`: конструктор блоків, надає `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`.
- `BlockRef`: подання лише для читання без копіювання на основі серіалізованих байтів, надає `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`.
- `Cursor`: двобічний курсор, надає `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`.
- `common_prefix_len`: обчислює найдовшу спільну довжину префікса двох зрізів байтів на основі векторних інструкцій.
- `Error`: перелік помилок, що повертається під час невдалого створення або перевірки; реалізує `Display` і `core::error::Error`.
