# eliasfano

Monoton o'suvchi (kamaymas) `u64` ketma-ketliklari uchun ixcham Elias-Fano kodlash-dekodlash kutubxonasi; `no_std` va nol kopiyali qarz olingan ko'rinishlarni qo'llab-quvvatlaydi, shuningdek [fearless_simd](https://crates.io/crates/fearless_simd) orqali to'plamli yuqori va quyi bitlarni ajratish hamda tiklashni tezlashtiradi.

SST blok ofset indeksi, teskari indeks ro'yxati kabi joylashuvga sezgir tartiblangan butun sonlar ketma-ketliklari uchun mo'ljallangan.

${ ./bench.md }

## Xususiyatlar

- Bit jihatdan ixcham quyi bitlar massivi va birlik kodlangan yuqori bitlar bitkartasini birlashtirib saqlaydi; saqlanadigan joy axborot nazariyasining quyi chegarasiga yaqin.
- Muntazam tanlanadigan `select1` indeksi doimiy vaqtda tasodifiy o'qish va tezkor keyingi elementni qidirish imkonini beradi.
- Serializatsiya formati magik son va versiya tekshiruvi bilan ta'minlangan; dekodlash bosqichida uzunlik, to'ldirish bitlari, tanlanma indeksi, oshib ketish chegaralari va monotonlik qat'iy tekshiriladi.
- `EliasFanoRef` orqali serializatsiyalangan baytlarni bevosita qarz olib ishlash imkonini beradi; qo'shimcha xotira ajratish va moslashtirish talablari yo'q.
- To'liq xavfsiz Rust implementatsiyasi, `unsafe` ishlari yo'q.

## Ishlatish namoyishi

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Monoton o'suvchi ofsetlar ketma-ketligini yarating, masalan, SST bloklari joylashuvlari yoki teskari indeks ro'yxatlarini.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Tasodifiy o'qish va keyingi elementni qidirish.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // To'plamli tasodifiy o'qish.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Serializatsiyalangan baytlardan bevosita nol kopiyali ko'rinish yarating.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Interfeyslar tavsifi

- `EliasFano`: ichki saqlashga ega kodlash-dekodlash strukturasidir; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` metodlarini taqdim etadi.
- `EliasFanoRef`: serializatsiyalangan baytlar yoki `EliasFano` asosida yaratiladigan nol kopiyali faqat o'qish ko'rinishidir; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` metodlarini taqdim etadi.
- `Iter`: barcha sonlarni tartib bilan aylanib chiqadigan iterator bo'lib, `Iterator` va `ExactSizeIterator` interfeyslarini amalga oshiradi.
- `Error`: kodlash va tekshiruv muvaffaqiyatsiz bo'lganda qaytariladigan xato enumeratsiyasi bo'lib, `Display` va `core::error::Error` interfeyslarini amalga oshiradi.
