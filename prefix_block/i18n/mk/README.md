# prefix_block

Библиотека за кодирање и декодирање на наредени блокови со инкрементални префикси и детерминистички точки за рестарт, со поддршка за `no_std` и позајмени прегледи без копирање.

Користи [eliasfano](https://crates.io/crates/eliasfano) за компактно индексирање на бајтовите поместувања на точките за рестарт и [fearless_simd](https://crates.io/crates/fearless_simd) за векторизирано пресметување на должината на заедничкиот префикс меѓу соседните клучеви; погоден е за SST-податочни блокови и компактни блокови со метадата на објекти.

${ ./bench.md }

## Карактеристики

- Строго се бараат записаните клучеви да се зголемуваат според бајтовскиот редослед; дуплирани или неуредени клучеви се одбиваат
- Според интервалот за рестарт се складираат целосните клучеви и инкременталните суфикси на префиксите, а варијабилно-целобројното кодирање го намалува оптоварувањето од повторените префикси
- Бајтовите поместувања на точките за рестарт се кодираат со Elias-Fano, а при декодирање се користи двојно пребарување преку преглед без копирање
- Крајот содржи магичен број, верзија, резервирани знаци и проверка на должината; скратени, оштетени или неважечки распореди се враќаат како грешки без да предизвикаат пропаѓање
- `get` извршува пребарување без алокација на купот и враќа сечка на позајмена вредност; двонасочниот курсор овозможува минување во напред и во назад
- Чиста и безбедна Rust-имплементација, без ниту еден `unsafe`

## Пример за употреба

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Запишување клучеви на објекти за повеќе корисници што строго се зголемуваат според бајтовскиот редослед.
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

  // Проверка без копирање и извршување пребарување по поента.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Лоцирање на првиот клуч што е поголем или еднаков на целта и минување нанапред.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Опис на интерфејсот

- `DEFAULT_RESTART_INTERVAL`: константа за стандардниот интервал меѓу точките за рестарт
- `BlockBuilder`: градител на блокови што ги нуди `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` и `finish_into`
- `BlockRef`: само за читање преглед без копирање заснован на серијализирани бајтови, што ги нуди `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` и `iter`
- `Cursor`: двонасочен курсор што ги нуди `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` и `seek_to_last`
- `common_prefix_len`: ја пресметува должината на најдолгиот заеднички префикс меѓу две сечки од бајтови со помош на векторски инструкции
- `Error`: еденстев за грешки што се враќа при неуспех при изградба или проверка, а имплементира `Display` и `core::error::Error`
