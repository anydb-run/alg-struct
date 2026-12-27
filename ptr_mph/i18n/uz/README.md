# ptr_mph

Statik yagona kalitlar toʻplami uchun moʻljallangan PtrHash minimal mukammal qovushoq kutubxonasi; `no_std` va nol nusxalashli ijaraviy koʻrinishlarni qoʻllab-quvvatlaydi, ortiqcha joylashuvlarni qayta kartaish uchun [eliasfano](https://crates.io/crates/eliasfano) siqishidan, bayt kalitlarini qovushoqlash uchun [ihash](https://crates.io/crates/ihash)dan, ommaviy qovushoq aralashtirish va yoʻnaltiruvchi qiymatlarni hisoblashni tezlashtirish uchun esa [fearless_simd](https://crates.io/crates/fearless_simd)dan foydalanadi.

Lugʻat indekslari, statik marshrut jadvallari, faqat oʻqish uchun kalit-qimmat snapshotlari kabi past xotira sarfi va doimiy vaqtda joylashuvni aniqlash talab etiladigan holatlar uchun mos.

${ ./bench.md }

## Xususiyatlar

- Doimiy kenglikdagi yoʻnaltiruvchi qiymatlar va 60/30 ogʻishli kovaklash strategiyasidan foydalaniladi; katta kovaklar avval joylashtiriladi hamda chegaralangan kuka tashlab chiqarish usuli bilan uygʻunlashtiriladi
- Ortiqcha joylashuvlar [eliasfano](https://crates.io/crates/eliasfano) yordamida monoton kamaymaydigan ketma-ketlik sifatida kodlanadi, nol nusxalashli ijaraviy qidiruvlarni qoʻllab-quvvatlaydi
- Qurish bosqichida takroriy qovushoqlar aniqlanib kirish rad etiladi, shu tariqa yashirin toʻqnashuvlarning oldi olinadi
- Serializatsiya formati maxsus belgi va versiya tekshiruvini oʻz ichiga oladi; dekodlash bosqichida boshlangʻich maydonlar, uzunlik chegaralari va qayta kartaish qiymatlari diapazoni qatʼiy tekshiriladi
- `PtrMphRef` orqali serializatsiyalangan baytlarni bevosita ijaraga olish imkoniyati beriladi, qoʻshimcha xotira ajratish yoki moslashtirish talablari kerak emas
- Sof xavfsiz Rust implementatsiyasi, bitta ham `unsafe` yoʻq

## Foydalanish namoyishi

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Statik satr kalitlari toʻplami asosida minimal mukammal qovushoq jadvalini qurish.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Har bir kalitning 0..len oraligʻidagi joylashuvga yagona aks ettirilishini tekshirish.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Qidiruv indekslarini ommaviy aralashtirish uchun SIMDdan foydalanish.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Serializatsiyalangan baytlardan bevosita nol nusxalashli koʻrinish yaratish.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Interfeys tavsifi

- `PtrMph`: pastki saqlashga ega minimal mukammal qovushoq jadvali; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` metodlarini taqdim etadi
- `PtrMphRef`: serializatsiyalangan baytlar yoki `PtrMph` asosidagi nol nusxalashli faqat oʻqish koʻrinishi; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` metodlarini taqdim etadi
- `Error`: qurish va dekodlash muvaffaqiyatsizligida qaytariladigan xatolar enumeratsiyasi; `Display` va `core::error::Error`ni amalga oshiradi
