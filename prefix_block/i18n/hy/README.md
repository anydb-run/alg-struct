# prefix_block

Դետերմինիստ վերագործարկման կետերի նախածանցային ինկրեմենտային կարգավորված բլոկների կոդավորման ու ապակոդավորման գրադարան, որն աջակցում է `no_std`-ին և զրոյական պատճենմամբ վարձակալված տեսքերին։

Օգտագործում է [eliasfano](https://crates.io/crates/eliasfano)-ն՝ վերագործարկման կետերի բայթային շեղումները խիտ ձևով ինդեքսավորելու համար, և [fearless_simd](https://crates.io/crates/fearless_simd)-ը՝ հարևան բանալիների ընդհանուր նախածանցի երկարությունը վեկտորացված կերպով հաշվարկելու համար։ Հարմար է SST տվյալների բլոկների և խիտ օբյեկտային մետատվյալների բլոկների համար։

${ ./bench.md }

## Հատկանիշներ

- Խստորեն պահանջում է, որ գրվող բանալիները բայթային կարգով լինեն աճող, և մերժում է կրկնվող կամ խառն կարգով բանալիները
- Վերագործարկման միջակայքերով պահպանում է ամբողջական բանալիներն ու նախածանցային ինկրեմենտային հետածանցները՝ կրկնվող նախածանցների ծախսը նվազեցնելու համար՝ կիրառելով փոփոխական երկարությամբ ամբողջ թվերի կոդավորում
- Օգտագործում է Elias-Fano կոդավորում՝ վերագործարկման կետերի բայթային շեղումները կոդավորելու համար, իսկ ապակոդավորող կողմը զրոյական պատճենմամբ տեսքի միջոցով կատարում է երկուական որոնում
- Վերջում առկա են կախարդ թիվ, տարբերակ, պահպանվող նշաններ և երկարության ստուգում․ կրճատված, վնասված կամ անօրինական դասավորությամբ մուտքի դեպքում վերադարձվում է սխալ՝ առանց փլուզման առաջացնելու
- `get`-ը առանց կույժի հատկացման որոնում է և վերադարձնում վարձակալված արժեքի սլայս, իսկ երկկողմ կուրսորը թույլ է տալիս իրականացնել ինչպես ուղիղ, այնպես էլ հակադարձ անցումներ
- Լիովին անվտանգ Rust իրականացում՝ առանց `unsafe`-ի

## Օգտագործման օրինակ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Գրում ենք բայթային կարգով խստորեն աճող բազմաշահագործող օբյեկտների բանալիներ։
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

  // Զրոյական պատճենմամբ ստուգում և կատարում ենք կետային որոնում։
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Գտնում ենք թիրախից փոքր չլինող առաջին բանալին և անցնում դեպի հետ։
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Միջերեսի նկարագրություն

- `DEFAULT_RESTART_INTERVAL`՝ վերագործարկման կետերի միջակայքի լռելյայն հաստատուն
- `BlockBuilder`՝ բլոկի կառուցիչ, որն ապահովում է `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` և `finish_into` մեթոդներ
- `BlockRef`՝ սերիալացված բայթերի վրա հիմնված զրոյական պատճենմամբ միայն կարդալու տեսք, որն ապահովում է `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` և `iter` մեթոդներ
- `Cursor`՝ երկկողմ կուրսոր, որն ապահովում է `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` և `seek_to_last` մեթոդներ
- `common_prefix_len`՝ վեկտորային հրահանգների միջոցով երկու բայթային սլայսների երկարագույն ընդհանուր նախածանցի երկարությունը հաշվարկող մեթոդ
- `Error`՝ կառուցման և ստուգման ձախողման դեպքում վերադարձվող սխալների հաշվարկ, որն իրականացնում է `Display`-ն ու `core::error::Error`-ը
