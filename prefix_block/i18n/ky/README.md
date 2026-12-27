# prefix_block

Аныкталган кайра иштетүү чекиттеринин префикстүү инкременттик иреттүү блокторун коддоо-декоддоо китепканасы, `no_std` режимин жана нөл көчүрүүдөгү карызга алынган көрүнүштөрдү колдойт.

[eliasfano](https://crates.io/crates/eliasfano) менен кайра иштетүү чекиттеринин байттык офсеттерин тыгыз индекстөө, [fearless_simd](https://crates.io/crates/fearless_simd) менен коңшу ачкычтардын орток префиксинин узундугун векторлоштуруу, SST маалымат блокторуна жана тыгыз объект метадата блокторуна ылайыктуу.

${ ./bench.md }

## Өзгөчөлүктөр

- Жазылуучу ачкычтар байттык ирет боюнча сөзсүз өсүүчү болушу талап кылынат, кайталанган же иретсиз ачкычтар кабыл алынбайт
- Кайра иштетүү аралыгына ылайык толук ачкычтар менен префикстүү инкременттик суффикстер сакталат, өзгөрмө узундуктагы бүтүн сан коддору менен айкалышып кайталануучу префикстердин чыгымдарын азайтат
- Elias-Fano коддору менен кайра иштетүү чекиттеринин байттык офсеттери коддолот, декоддоочу тарап нөл көчүрүү аркылуу алынган көрүнүштү колдонуп экилик издөө менен жайгашкан жерин аныктайт
- Акырында магиялык сан, версия, задел белгилер жана узундукту текшерүү бар; кыскартылган, бузулган же жараксыз жайгаштырылган киргизүүлөрдө кыйроого алып келбестен ката кайтарылат
- `get` стектен бөлүштүрүүсүз издеп, карызга алынган маанинин слайсын кайтарат; эки багыттуу курсор иреттүү жана тескери иреттүү өтүүнү колдойт
- Таза коопсуз Rust ишке ашырылышы, эч кандай `unsafe` жок

## Колдонуу мисалы

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Байттык ирет боюнча сөзсүз өсүүчү көп колдонуучулуу объект ачкычтарын жазуу.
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

  // Нөл көчүрүү менен текшерүү жана чекиттик издөөнү аткаруу.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Максатка барабар же андан чоң биринчи ачкычка табылып, андан кийинкилерге өтүү.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Интерфейске түшүндүрмө

- `DEFAULT_RESTART_INTERVAL`: кайра иштетүү чекиттеринин демейки аралыгын белгилеген туруктуу
- `BlockBuilder`: блок куруучу; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` ыкмаларын берет
- `BlockRef`: сериалдаштырылган байттарга негизделген нөл көчүрүүдөгү окуп гана көрүнүш; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` ыкмаларын берет
- `Cursor`: эки багыттуу курсор; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` ыкмаларын берет
- `common_prefix_len`: вектордук командалар менен эки байт слайсынын эң узун орток префиксинин узундугун эсептейт
- `Error`: куруу жана текшерүү ийгиликсиз болгондо кайтарылуучу ката перечиси; `Display` жана `core::error::Error` интерфейстерин ишке ашырат
