# prefix_block

Белгілі бір қайта іске қосу нүктелері бойынша префикстік инкременттік реттелген блоктарды кодтау/декодтау кітапханасы, `no_std` режимі мен нөлдік көшіру арқылы қарызға алынған көріністерді қолдайды.

[eliasfano](https://crates.io/crates/eliasfano) арқылы қайта іске қосу нүктелерінің байттық ығысуларын ықшам индекстеп, [fearless_simd](https://crates.io/crates/fearless_simd) арқылы көрші кілттердің ортақ префикс ұзындығын векторландырылған есептеумен анықтайды; SST дерек блоктары мен ықшам объект метадеректері блоктарына қолайлы.

${ ./bench.md }

## Сипаттамалар

- Жазылатын кілттердің байттық рет бойынша өсуі қатаң талап етіледі; қайталанатын немесе ретсіз кілттер қабылданбайды
- Қайта іске қосу аралығына сәйкес толық кілттер мен префикстік инкрементті қойындылар сақталады; өзгермелі ұзындықты бүтін сандарды кодтау қайталанатын префикстердің шығынын азайтады
- Қайта іске қосу нүктелерінің байттық ығысулары Elias-Fano кодтауымен сақталады; декодтау кезінде нөлдік көшіру көрінісі арқылы екілік іздеу жүргізіледі
- Соңында магиялық сан, нұсқа, резервтелген белгілер және ұзындық тексеруі бар; қысқарған, зақымданған немесе жарамсыз құрылымдағы кіріс деректерінде қателік қайтарылып, құлдырау тудырылмайды
- `get` функциясы кучадан орын бөлмей іздеп, қарызға алынған мәндер тізбегін қайтарады; тізбекті және кері ретпен өтуге мүмкіндік беретін екі бағытты курсор ұсынады
- Толық қауіпсіз Rust іске асырылымы, `unsafe` қолданылмайды

## Қолдану мысалы

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Байттық рет бойынша қатаң өсетін бірнеше жалдаушыға арналған объект кілттерін жазу.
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

  // Нөлдік көшіру арқылы тексеру және нақты нүктеден іздеу орындау.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Мақсаттан кем емес алғашқы кілтті тауып, одан кейінгі элементтермен өту.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Интерфейстерге түсініктеме

- `DEFAULT_RESTART_INTERVAL`: қайта іске қосу нүктелерінің қалыпты аралығын белгілейтін тұрақты
- `BlockBuilder`: блок құрушы; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` әдістерін ұсынады
- `BlockRef`: сериалданған байттар негізіндегі нөлдік көшіру арқылы тек оқу көрінісі; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` әдістерін ұсынады
- `Cursor`: екі бағытты курсор; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` әдістерін ұсынады
- `common_prefix_len`: векторлық нұсқаулар арқылы екі байт тізбегінің ең ұзақ ортақ префикс ұзындығын есептейді
- `Error`: құру мен тексеру кезіндегі сәтсіздіктерде қайтарылатын қателік перечисленімі; `Display` және `core::error::Error` іске асырылған
