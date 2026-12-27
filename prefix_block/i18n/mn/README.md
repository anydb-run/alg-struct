# prefix_block

Тодорхой дахин эхлэх цэгийн префиксийн нэмэгдэлтэй дараалалтай блокуудын кодчлох-загнах сан, `no_std` болон копи хийхгүй зээлсэн үзэгдлийг дэмждэг.

[eliasfano](https://crates.io/crates/eliasfano)-г ашиглан дахин эхлэх цэгүүдийн байтын шилжилтийг шахмал индекслэх, [fearless_simd](https://crates.io/crates/fearless_simd)-г ашиглан хөрш түлхүүрүүдийн хамтын префиксийн уртыг векторчилж тооцоолох бөгөөд SST өгөгдлийн блок болон шахмал объект метадата блокд тохиромжтой.

${ ./bench.md }

## Үзүүлэлт

- Бичигдэх түлхүүрүүд байтын дарааллаар хатуу өсөх ёстой бөгөөд давхар эсвэл дараалал алдсан түлхүүрийг татан буулгана.
- Дахин эхлэх интервал тутамд бүрэн түлхүүр болон префиксийн нэмэгдэлтэй суффиксийг хадгалж, хувьсах урттай бүтэн тооны кодчлолтой хослуулан давтагдах префиксийн зардлыг бууруулна.
- Дахин эхлэх цэгүүдийн байтын шилжилтийг Elias-Fano кодчлолоор хадгалж, тайлбарлагч талд копи хийхгүй үзэгдлээр бинаар хайлтын аргаар байршлыг тогтооно.
- Сүүлд ид шидийн тоо, хувилбар, хадгалагдсан тэмдэглэгээ болон уртын шалгалт байдаг бөгөөд тасарсан, гэмтсэн эсвэл зөв бус бүтэцтэй оролтод сүйрэл үүсгэлгүйгээр алдаа буцаана.
- `get` нь кучагүй хайлт хийж зээлсэн утгын хэсгийг буцаах, мөн хоёр чиглэлтэй курсор ашиглан дараалал болон урвуу дарааллаар давтах боломжийг хангана.
- Цэвэр аюулгүй Rust-ээр хэрэгжсэн бөгөөд нэг ч `unsafe` ашиглаагүй.

## Хэрэглээний жишээ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Байтын дарааллаар хатуу өсөх олон түрээслэгчийн объект түлхүүрүүдийг бичнэ.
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

  // Копи хийхгүйгээр шалгаж, цэгийн хайлт гүйцэтгэнэ.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Байнгаас их буюу түүнтэй тэнцүү анхны түлхүүрийг олоод дараах тал руу давтана.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Интерфейсийн тайлбар

- `DEFAULT_RESTART_INTERVAL`: Дахин эхлэх цэгүүдийн анхдагч интервалын тогтмол
- `BlockBuilder`: Блок бүтээгч бөгөөд `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` аргачлалыг хангана.
- `BlockRef`: Сериалчилсан байтад суурилсан, копи хийхгүйгээр зөвхөн унших үзэгдэл бөгөөд `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` аргачлалыг хангана.
- `Cursor`: Хоёр чиглэлтэй курсор бөгөөд `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` аргачлалыг хангана.
- `common_prefix_len`: Векторчилсан заавар ашиглан хоёр байтын хэсгийн хамгийн урт хамтын префиксийн уртыг тооцоолно.
- `Error`: Бүтээх болон шалгах явцад алдаа гарвал буцаах алдааны тодорхойлолт бөгөөд `Display` болон `core::error::Error`-ийг хэрэгжүүлнэ.
