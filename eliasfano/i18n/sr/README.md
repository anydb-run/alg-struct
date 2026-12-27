# eliasfano

Компактна библиотека за кодирање и декодирање Елијас–Фано за монотоно неопадне секвенце `u64`, подржава `no_std` и позајмљени приказ без копирања, те убрзава групно раздвајање и враћање нижих и виших битова преко [fearless_simd](https://crates.io/crates/fearless_simd).

Погодна за просторно осетљиве сценарије са уређеним целим бројевима, попут индекса помераја SST блокова и инверзних спискова.

${ ./bench.md }

## Карактеристике

- Комбиновано складиштење битовски компактног низа нижих битова и битмапа виших битова засноване на унирном кодирању, уз просторну заузетост блиску теоријској доњој граници информације
- Периодично узорковани `select1` индекс омогућава насумично читање у константном времену и брзо проналажење следећег елемента
- Формат серијализације са магичним бројем и провером верзије; фаза декодирања строго ваљда дужину, битове падовања, индексе узорковања, границе преливања и монотоност
- Обезбеђује `EliasFanoRef` за директно позајмљивање серијализованих бајтова, без додатне алокације меморије и захтева за поравнање
- Чиста и безбедна Rust реализација, без иједног `unsafe` блока

## Пример употребе

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Конструишите монотоно неопадну секвенцу помераја, попут позиција SST блокова или инверзног списка.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Насумично читање и проналажење следећег елемента.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Групно насумично читање.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Директно конструисање приказа без копирања из серијализованих бајтова.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Опис интерфејса

- `EliasFano`: структура за кодирање и декодирање која поседује основно складиште, пружа методе `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` и `bits_per_entry`
- `EliasFanoRef`: самочитајући приказ без копирања заснован на серијализованим бајтовима или `EliasFano`, пружа методе `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` и `max_val`
- `Iter`: итератор који прелази све вредности по редоследу, реализује `Iterator` и `ExactSizeIterator`
- `Error`: енумерација грешака која се враћа при неуспеху кодирања или провере, реализује `Display` и `core::error::Error`
