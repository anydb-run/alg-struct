# eliasfano

Монотон буурахгүй `u64` дараалалд зориулсан компакт Elias-Fano кодлох/декодлох сан, `no_std` ба хулгаанагүй зээлсэн харагдах байдлыг дэмжиж, [fearless_simd](https://crates.io/crates/fearless_simd)-ээр багаар өндөр/доод орон задалж сэргээх хурдаслалтай.

SST блогийн шилжилтийн индекс, урвуу дараалал зэрэг орон зай мэдрэмтжтэй эрэмбэлсэн бүтэн тооны дарааллын байгууламжид тохиромжтой.

${ ./bench.md }

## Онцлог

- Компакт доод орон масив ба нэгтгэх кодлалын өндөр орон бит зураглалыг хослон хадгалж, орон зай нь мэдээллийн онолын доод хязгаарт ойрхон
- Тогтмол зурвасчлалт `select1` индекс, тогтмол хугацаанд санамсаргүй уншлал болон хурдан дараагийн хайлтыг дэмжнэ
- Сериализаци хийсэн формат маг тоо ба хувилбар шалгалттай, декодлалын үе шувуунд урт, зай татах бит, зурвасчлалт индекс, гоймрол хязгаар, монотон байдлыг хатуу шалгах
- `EliasFanoRef` нь сериализаци хийсэн битүүг шууд зээлж, нэмэлт санах ойн албан болон зэрэгцүүлэх шаардлагагүй
- Цэв аюулгүй Rust гүйцэтгэл, `unsafe`-гүй

## Ашиглалтын загвар

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Монотон буурахгүй шилжилт дараалал бүрдүүлэх, жишээ нь SST блок байрлал эсвэл урвуу дараалал.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Санамсаргүй уншлал болон дараагийн хайлт.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Багаар санамсаргүй уншлал.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Шууд сериализаци хийсэн битүүгээр хулгаанагүй харагдах байдал бүрдүүлэх.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Тусгай хэсгийн тайлбар

- `EliasFano`: Доод талын хадгалалтыг эзэлсэн кодлох/декодлох бүтэц, `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` -үүдийг дэмжнэ
- `EliasFanoRef`: Сериализаци хийсэн битүү эсвэл `EliasFano` дээр суурилсан хулгаанагүй зөвхөн унших харагдах байдал, `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` -үүдийг дэмжнэ
- `Iter`: Бүх утгыг эрэмбэлэн дагах итератор, `Iterator` болон `ExactSizeIterator` гүйцэтгэсэн
- `Error`: Кодлох эсвэл шалгах үйлдэл амжилтгүй бол ялгах алдаа enum, `Display` болон `core::error::Error` гүйцэтгэсэн
