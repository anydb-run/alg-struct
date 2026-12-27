# ptr_mph

Статик өвөрмөц түлхүүрийн олонлогт зориулсан PtrHash-ийн хамгийн бага төгс хэшийн номын сан бөгөөд `no_std` болон тэг хуулбартай зээлсэн харахыг дэмжиж, [eliasfano](https://crates.io/crates/eliasfano)-г ашиглан халилтын дахин зураглалыг шахаж, [ihash](https://crates.io/crates/ihash)-аар байт түлхүүрийн хэш өгч, [fearless_simd](https://crates.io/crates/fearless_simd)-ийн тусламжтайгаар багц хэш холих болон жолоодох утгын тооцоог хурдасгадаг.

Толь бичгийн индекс, статик маршрутын хүснэгт, зөвхөн уншигдах түлхүүр-утгын агшин зураг зэрэг бага санах ойн зарцуулалт болон тогтмол хугацааны байршлыг эрэлхийлдэг нөхцөлд тохиромжтой.

${ ./bench.md }

## Онцлог

- Тогтсон өргөнтэй жолоодох утга болон 60/30 хазайлттай хувин хуваарилах стратегийг ашиглаж, том хувинг түрүүлж байрлуулах бөгөөд хязгаарлагдмал хөхөө шувууны нүүлгэлттэй хослуулдаг
- Халих слотууд [eliasfano](https://crates.io/crates/eliasfano)-ээр монотон буурахгүй дараалал болгон кодлогдож, тэг хуулбартай зээлж асуулга хийхийг дэмждэг
- Бүтээлтийн үед давхардсан хэшийг илрүүлж оролтыг татгалздаг тул чимээгүй зөрчил үүсэхээс сэргийлдэг
- Сериалчлалын формат магик тоо болон хувилбарын шалгалтыг агуулж, декодлох үед толгойн талбарууд, уртын хязгаар, дахин зурагласан утгын мужийг чанд шалгадаг
- `PtrMphRef` нь сериалчлагдсан байтуудыг шууд зээлдэг бөгөөд нэмэлт санах ойн хуваарилалт, зэрэгцүүлэлт шаарддаггүй
- Цэвэр аюулгүй Rust хэрэгжүүлэлт, тэг `unsafe`

## Хэрэглээний жишээ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Статик тэмдэгт мөрийн түлхүүрийн олонлогт үндэслэн хамгийн бага төгс хэш хүснэгт байгуулна.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Түлхүүр бүр 0..len доторх слот руу өвөрмөцөөр буулгагдсаныг шалгана.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ашиглан багц холимог асуулгын индексжүүлэлт хийнэ.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Цувралчлагдсан байтаас шууд тэг хуулбартай харагдац байгуулна.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Интерфейсийн тайлбар

- `PtrMph`: доод хадгалалтыг эзэмшдэг хамгийн бага төгс хэш хүснэгт бөгөөд `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` зэргийг өгнө.
- `PtrMphRef`: цувралчлагдсан байт эсвэл `PtrMph` дээр үндэслэсэн тэг хуулбартай зөвхөн унших харагдац бөгөөд `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`-г өгнө.
- `Error`: бүтээх болон задлан унших үед гарсан алдааг буцаах алдааны enum бөгөөд `Display` ба `core::error::Error`-ийг хэрэгжүүлдэг.
