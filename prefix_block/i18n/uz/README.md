# prefix_block

Qat'iyiylik asosida ishlaydigan qayta ishga tushirish nuqtalari prefiksi o'sishli tartibli bloklarni kodlash-dekodlash kutubxonasi, `no_std` va nol nusxalashli ijaraviy ko'rinishlarni qo'llab-quvvatlaydi.

[eliasfano](https://crates.io/crates/eliasfano) yordamida qayta ishga tushirish nuqtalarining bayt ofsetlarini ixcham indekslaydi, [fearless_simd](https://crates.io/crates/fearless_simd) yordamida qo'shni kalitlarning eng uzun umumiy prefiks uzunligini vektorlashtirilgan hisoblash orqali aniqlaydi; SST ma'lumot bloklari va ixcham obyekt metama'lumotlari bloklari uchun mos keladi.

${ ./bench.md }

## Xususiyatlar

- Yoziladigan kalitlar bayt tartibiga ko'ra qat'iy o'sib borishini talab qiladi; takroriy yoki tartibsiz kalitlarni qabul qilmaydi
- Qayta ishga tushirish oralig'i bo'yicha to'liq kalitlarni va prefiks o'sishli sufikslarni saqlaydi; o'zgaruvchan uzunlikli butun sonlar kodlashi yordamida takroriy prefikslar xarajatlarini kamaytiradi
- Elias-Fano kodlashi yordamida qayta ishga tushirish nuqtalarining bayt ofsetlarini saqlaydi; dekodlovchi tomon nol nusxalashli ko'rinish orqali ikkilik qidiruv bilan joylashuvni aniqlaydi
- Oxirida maxsus son, versiya, zaxira belgilari va uzunlik tekshiruvi mavjud; kesilgan, buzilgan yoki noqonuni tuzilishga ega kirishlarda qulashni yuzaga keltirmay, xato qaytaradi
- `get` orqali dastgoh ajratmasdan qidiruv bajariladi va ijaraviy qiymatlar kesmasi qaytariladi; ikki tomonlama kursor yordamida to'g'ri va teskari tartibda o'tishni qo'llab-quvvatlaydi
- To'liq xavfsiz Rust implementatsiyasi, nol `unsafe`

## Foydalanish namoyishi

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Bayt tartibiga ko'ra qat'iy o'sib boruvchi ko'p tenantli obyekt kalitlarini yozish.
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

  // Nol nusxalash asosida tekshirish va nuqtali qidiruvni bajarish.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Maqsaddan kichik bo'lmagan birinchi kalitni topish va undan keyingilarga o'tish.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interfeys tushuntirishlari

- `DEFAULT_RESTART_INTERVAL`: qayta ishga tushirish nuqtalari orasidagi standart oraliq doimiy qiymati
- `BlockBuilder`: blok quruvchisi; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` metodlarini taqdim etadi
- `BlockRef`: serializlangan baytlar asosidagi nol nusxalashli faqat o'qish ko'rinishi; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` metodlarini taqdim etadi
- `Cursor`: ikki tomonlama kursor; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` metodlarini taqdim etadi
- `common_prefix_len`: vektorli ko'rsatmalar yordamida ikkita bayt kesmasining eng uzun umumiy prefiks uzunligini hisoblaydi
- `Error`: qurish va tekshiruv muvaffaqiyatsiz bo'lganda qaytariladigan xato enumeratsiyasi; `Display` va `core::error::Error` implementatsiyalarini taqdim etadi
