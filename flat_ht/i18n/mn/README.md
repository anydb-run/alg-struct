# flat_ht

Өгөгдлийн сангийн хэш холболт, хэш агрегаци, давхардлыг арилгах операторуудад зориулсан вектор хайлтын хавтгай хэш-таблицын сан. Цэвэр аюулгүй Rust-ээр хэрэгжүүлсэн, `no_std`-ийг дэмждэг. [fearless_simd](https://crates.io/crates/fearless_simd)-ийн тусламжтайгаар нэг зэрэгд 16 хяналтын байтыг зэрэгцээ тохируулж, 7 битийн хуулбар болон 87.5%-ийн дээд ачааллын коэффициентийг ашиглан кэш таарлын нягтралыг нэмэгдүүлнэ.

## Үзүүлэлтүүд

- 16 сувагт вектор хяналтын бүлэг: `match_byte` хяналтын байтуудыг зэрэгцээ шүүж, нэг кэш мөр уншихад л хүчин төгөлдөр бус хайлтын ихэнхийг хасна
- `FlatMultiMap`: Дотроос шигдсэн мөрний гинж, өөр өөр хэш сувгийн ачааллыг тус тусад нь тооцдог. Давтагдах түлхүүрийн хазайлт нь утгагүй хэмжээ нэмэгдүүлэлтийг өдөрхийхгүй, 32 битийн индексийн дээд хязгаарыг давбал илчилсэн алдаа буцаана
- `FlatGroupTable`: Хэш агрегаци болон давхардлыг арилгахад тасралтгүй нягт бүлгийн дугааруудыг хуваарилж, түлхүүрийн өгөгдлийг гадаад баганадсан хэлбэр эсвэл санах ойн буферт хуулалтгүйгээр үлдээнэ
- Нэг ч `unsafe` ашиглаагүй хэрэгжилт, `no_std` дээр `alloc`-ыг дэмждэг

## Хэрэглээний жишээ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Хэш холболтын барилгын талд олон утгат тодруулга; давтагдах түлхүүр болон хоосон мөрийг дэмжинэ.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Хэш агрегаци болон давхардлыг арилгах тасралтгүй бүлгийн дугаарын таблиц.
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

## Интерфейсийн тайлбар

- `FlatMultiMap` болон `ChainIter`: Олон утгат мөрний гинж хэш-таблиц ба гинжин итератор; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` аргаар хангана
- `FlatGroupTable`: Нягт бүлгийн дугаарын хэш-таблиц; `find`, `find_or_insert`, `clear` аргаар хангана
- `match_byte`: 16 байтын хяналтын бүлгийг вектор хэмжээгээр тохируулах функц
- `Error`: Индекс хязгаараас давсан алдааны энумераци
