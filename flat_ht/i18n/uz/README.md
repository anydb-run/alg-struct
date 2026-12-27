# flat_ht

Ma'lumotlar ombori hash-ulanish, hash-jamlash va takrorlardan tozalash operatorlariga mo'ljallangan vektorli qidiruv tekis hash-jadval kutubxonasi; to'liq xavfsiz Rust implementatsiyasi, `no_std`ni qo'llab-quvvatlaydi. [fearless_simd](https://crates.io/crates/fearless_simd) yordamida bitta operatsiyada 16 ta boshqaruv baytini parallel solishtiradi; 7 bitli fingerprint va 87.5% maksimal yuklanish omili orqali keshga tushish zichligini oshiradi.

## Xususiyatlar

- 16 slotli vektorli boshqaruv guruhi: `match_byte` boshqaruv baytlarini parallel saralab, bitta kesh satrini o'qish orqali bekor qidiruvlarning aksariyatini chiqarib tashlaydi
- `FlatMultiMap`: ichiga o'rnatilgan qator-zanjirli ro'yxat; turli hash-slotlari bo'yicha yuklanishni hisoblaydi, takroriy kalitlar og'ishi befoyda kengaytirishga olib kelmaydi, 32 bitli indeks chegarasidan oshsa aniq xato qaytaradi
- `FlatGroupTable`: hash-jamlash va takrorlardan tozalash uchun uzluksiz zich guruh raqamlarini ajratadi; kalit ma'lumotlari tashqi ustunli yoki xotira buferida nusxalanmasdan saqlanadi
- `unsafe` kodisiz implementatsiya, `no_std` va `alloc`ni qo'llab-quvvatlaydi

## Foydalanish namoyishi

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash-ulanish tuzilish qismidagi ko'p qiymali akslantirish; takroriy kalitlar va bo'sh qatorlar qo'llab-quvvatlanadi.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash-jamlash va takrorlardan tozalash uchun uzluksiz guruh raqamlari jadvali.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Interfeys tushuntirishlari

- `FlatMultiMap` va `ChainIter`: ko'p qiymali qator-zanjirli hash-jadval hamda zanjirli iteratsiya; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` metodlarini taqdim etadi
- `FlatGroupTable`: zich guruh raqamlari hash-jadvali; `find`, `find_or_insert`, `clear` metodlarini taqdim etadi
- `match_byte`: 16 baytli boshqaruv guruhini vektorli solishtirish funksiyasi
- `Error`: indeks chegarasidan oshish xatosi enumeratsiyasi
