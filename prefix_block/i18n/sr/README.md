# prefix_block

Библиотека за кодирање и декодирање пореданих блокова са порастом префикса у односу на детерминистичке тачке поновног покретања, са подршком за `no_std` и позајмљене приказе без копирања.

Користи [eliasfano](https://crates.io/crates/eliasfano) за компактно индексирање бајтовских помераја тачака поновног покретања и [fearless_simd](https://crates.io/crates/fearless_simd) за векторизовано израчунавање дужине заједничког префикса суседних кључева; погодна за SST блокове података и компактне блокове метаподатака објеката.

${ ./bench.md }

## Карактеристике

- Строго захтева да се кључеви уписују у растућем бајтовском редоследу и одбацује дупликате или кључеве ван редоследа
- У складу са интервалом поновног покретања чува пуне кључеве и суфиксе са порастом у односу на префикс, уз примену кодирања целих бројева променљиве дужине ради смањења трошкова поновљених префикса
- Користи Elias-Fano кодирање за бајтовске помераје тачака поновног покретања, при чему страна за декодирање обавља бинарну претрагу преко приказа без копирања
- Крајњи део садржи магични број, верзију, резервисане ознаке и проверу дужине; за скраћене, оштећене или неважеће распореде враћа грешку уместо да изазове рушење
- `get` обавља претрагу без алокације на хепу и враћа сечак позајмљених вредности, уз двосмерни курсор за секвенцијално и обрнуто итерирање
- Чиста и безбедна реализација у Rust-у, без иједног `unsafe`

## Пример употребе

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Уписује кључеве објеката више корисника који су строго порасли у бајтовском редоследу.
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

  // Обавља проверу без копирања и извршава претрагу по тачки.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Лоцира први кључ који је већи или једнак циљу и наставља итерирање унапред.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Опис интерфејса

- `DEFAULT_RESTART_INTERVAL`: константа подразумеваног интервала тачака поновног покретања
- `BlockBuilder`: конструктор блокова који пружа `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` и `finish_into`
- `BlockRef`: приказ само за читање без копирања заснован на серијализованим бајтовима, који пружа `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` и `iter`
- `Cursor`: двосмерни курсор који пружа `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` и `seek_to_last`
- `common_prefix_len`: на основу векторских инструкција израчунава дужину најдужег заједничког префикса два сечка бајтова
- `Error`: енумерација грешака која се враћа при неуспеху изградње или провере, а реализује `Display` и `core::error::Error`
