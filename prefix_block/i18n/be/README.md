# prefix_block

Бібліятэка бінарнага кадавання/дэкадавання упарадкаваных блокаў з прыращэннем і прэфіксамі для вызначаных пунктаў перазапуску, з падтрымкай `no_std` і пазычных праглядаў без капіравання.

Выкарыстоўвае [eliasfano](https://crates.io/crates/eliasfano) для сціслага індэксавання байтавых зрухаў пунктаў перазапуску і [fearless_simd](https://crates.io/crates/fearless_simd) для вектарнага вылічэння даўжыні агульнага прэфікса суседніх ключоў; падыходзіць для блокаў даных SST і блокаў сціслага метаданых аб'ектаў.

${ ./bench.md }

## Асаблівасці

- Ключы абавязкова запісваюцца ў строга ўзрастаючым байтавым парадку; паўторныя або неупарадкаваныя ключы адхіляюцца.
- Поўныя ключы, а таксама прыращэнні прэфіксаў і суфіксы захоўваюцца з зададзеным інтэрвалам перазапуску; у спалучэнні з кадаваннем цэлых лікаў зменнай даўжыні гэта зніжае накладныя выдаткі на паўторныя прэфіксы.
- Байтавыя зрухі пунктаў перазапуску кадаваюцца з дапамогай Elias-Fano, а дэкадар знойдзенае становішча вызначае двайковым пошукам праз пазычны прагляд без капіравання.
- У канцы дадаюцца магічная лічба, версія, зарэзерваваныя сцягі і праверка даўжыні; скарочаныя, пашкоджаныя або несапраўдныя паводле структуры ўваходныя даныя выклікаюць памылку, а не крах.
- `get` выконвае пошук без выдзялення кучы і вяртае зрэз пазычных значэнняў; двухбаковы курсор падтрымлівае паслядоўны і зваротны абход.
- Рэалізацыя на чыстым бяспечным Rust, без `unsafe`.

## Прыклад выкарыстання

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Запіс шматкаліентных ключоў аб'ектаў у строга ўзрастаючым байтавым парадку.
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

  // Праверка без капіравання і выкананне пошуку па ключу.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Знайсці першы ключ, не меншы за мэтавы, і праходзіць далей.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Апісанне інтэрфейсаў

- `DEFAULT_RESTART_INTERVAL`: канстанта стандартнага інтэрвалу паміж пунктамі перазапуску.
- `BlockBuilder`: канструктар блокаў, які прапануе `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` і `finish_into`.
- `BlockRef`: толькі для чытання пазычны прагляд на аснове серыялізаваных байтаў без капіравання, які прапануе `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` і `iter`.
- `Cursor`: двухбаковы курсор, які прапануе `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` і `seek_to_last`.
- `common_prefix_len`: вылічэнне даўжыні найдаўжэйшага агульнага прэфікса двух зрэзаў байтаў з выкарыстаннем вектарных інструкцый.
- `Error`: пералік памылак, які вяртаецца пры няўдачах стварэння або праверкі і рэалізуе `Display` і `core::error::Error`.
