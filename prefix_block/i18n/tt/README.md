# prefix_block

Детерминантлы рестарт-нуқта, префикс-дельта тәртиптә булган блок кодек китапханәсе, `no_std` һәм нуль-копия берүчән күренмәләрне яклый.

[eliasfano](https://crates.io/crates/eliasfano) кулланып рестарт-нуқта байт офстларын тыгыз индекслый, [fearless_simd](https://crates.io/crates/fearless_simd) кулланып якын яткан ачкычларның уртак префикс озынлыгын векторлаштырып исәпли; SST мәгълүмат блоклары һәм тыгыз объект метамәгълүмат блоклары өчен яраклы.

${ ./bench.md }

## Үзенчәлекләр

- Язучы ачкычларның байт тәртип белән каты артучан булуын таләп итә, кабатланучы яки тәртиптән чыккан ачкычларны рәд итә
- Рестарт интервалы буенча тулы ачкыч һәм префикс-дельта суффикс саклана, үзгәрүчән озынлыклы сан кодлавы кабатланучы префикс чыгымларын киметә
- Elias-Fano кодлавы белән рестарт-нуқта байт офстларын кодлый, декодлаучы нуль-копия күренмә аша бинар эзләү белән урынны билгели
- Ахырда магия сан, версия, сакланган флаглар һәм озынлык тикшерү бар; киселгән, бозылган яки гамәли түгел структура кертемнәре хата кайтарып, краш китерми
- `get` җыючыда юк эзләү башкарып берүчән кыйммәт кисәген кайтара, икеле юнлелегән курсор белән эзлекле һәм кире тармакланышны яклый
- Төшенчә ялгышсыз Rust төзелеше, нуль `unsafe`

## Куллану күрсәтмәсе

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Байт тәртип белән каты артучан мульти-үзәч объект ачкычларын язу.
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

  // Нуль-копия тикшерү һәм нокта эзләвен башкару.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Максаттан зуррак яки тигез беренче ачкычны билгеләп, артка таба тармакланыш.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Интерфейс аңлатмасы

- `DEFAULT_RESTART_INTERVAL`: рестарт-нуқта интервалының тәэбирән константасы
- `BlockBuilder`: блок төзелешчесе, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` җитә
- `BlockRef`: сериализацияланган байтларга нигезләнгән нуль-копия укучан генә күренмә, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` җитә
- `Cursor`: икеле юнлелегән курсор, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` җитә
- `common_prefix_len`: вектор инструкцияләре нигезендә ике байт кисәгенең иң озын уртак префикс озынлыгын исәпли
- `Error`: төзелеш һәм тикшерү уңышсыз булганда кайтырылган хата эномы, `Display` һәм `core::error::Error` гамәл итә
