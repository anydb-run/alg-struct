# prefix_block

Китобхонаи рамзгузорӣ ва рамыбкунӣ барои блокҳои тартибдошта бо афзоиши префиксӣ дар нуқтаҳои дубораоғозшавии муайян, ки `no_std` ва дидҳои қарзгирии бекопиро дастгирӣ мекунад.

Ба воситаи [eliasfano](https://crates.io/crates/eliasfano) офсетҳои байтии нуқтаҳои дубораоғозшавиро бо нишондиҳандаи фишурда индексия мекунад ва бо [fearless_simd](https://crates.io/crates/fearless_simd) дарозии префикси муштараки калимаҳои ҳамсояро ба таври векторӣ ҳисоб мекунад; барои блокҳои додаҳои SST ва блокҳои фишурдаи метадодаи объектҳо мувофиқ аст.

${ ./bench.md }

## Хусусиятҳо

- Навиштани калимаҳо қатъиян мувофиқи тартиби афзоиши байтӣ талаб карда мешавад; калимаҳои такрорӣ ё бе тартиб рад карда мешаванд.
- Мувофиқи фосилаи дубораоғозшавӣ калимаи пурра ва пасомади афзоиши префиксӣ нигоҳ дошта мешаванд; бо рамзгузории ададҳои дарозии тағйирёбанда хароҷоти префиксҳои такрорӣ коҳиш дода мешавад.
- Офсетҳои байтии нуқтаҳои дубораоғозшавӣ бо рамзгузории Elias-Fano код карда мешаванд ва ҷониби рамыбкунӣ тавассути диди бекопӣ онҳоро бо ҷудокунии дуюмӣ муайян мекунад.
- Қисми охирин рақами сӣҳӣ, версия, байтҳои нишонаи захирашуда ва санҷиши дарозиро дар бар мегирад; барои вурудҳои буридашуда, вайроншуда ё тарҳи ғайриқонунӣ хато бармегардонад ва фурӯпоширо ба вуҷуд наорад.
- `get` бе ҷудокунии кӯҳ ба қиматҳои қарзгиришуда ҷустуҷӯ карда, порчаи қимати қарзгиришударо бармегардонад; курсори дуҷонибаро барои гузариши пайдарпай ва баръакс пешниҳод мекунад.
- Иҷроиши комилан бехатари Rust, бе ягон `unsafe`.

## Намоиши истифода

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Навиштани калимаҳои объектҳои бисёрмуштариӣ, ки бо тартиби байтӣ қатъиян афзоиш меёбанд.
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

  // Санҷиши бекопӣ ва иҷрои ҷустуҷӯи нуқтавӣ.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Ба аввалин калимаи калонтар ё баробар ба ҳадаф мерасад ва ба самти калимаҳои баъдӣ мегузаронад.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Шарҳи интерфейсҳо

- `DEFAULT_RESTART_INTERVAL`: константаи фарзиявии фосилаи нуқтаҳои дубораоғозшавӣ
- `BlockBuilder`: сохтмони блок, ки `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` ва `finish_into`-ро пешниҳод мекунад.
- `BlockRef`: диди ягона-хонандаи бекопӣ дар асоси байтҳои сериализатсияшуда, ки `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` ва `iter`-ро пешниҳод мекунад.
- `Cursor`: курсори дуҷониба, ки `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` ва `seek_to_last`-ро пешниҳод мекунад.
- `common_prefix_len`: дар асоси дастурҳои векторӣ дарозии максималии префикси муштараки ду порчаи байтиро ҳисоб мекунад.
- `Error`: перечи хатоҳо, ки ҳангоми нокомии сохтан ё санҷиш бармегардонад; `Display` ва `core::error::Error`-ро амалӣ мекунад.
