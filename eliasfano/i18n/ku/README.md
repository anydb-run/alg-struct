# eliasfano

Pirtûkxaneyeke kompakt a kodkirin û vekodkirina Elias-Fano ji bo rêzika `u64` ya monotonîk û ne-kêmbûyî; piştgirî dide `no_std` û dîtina deynkirî ya bê-kopekirin, û bi [fearless_simd](https://crates.io/crates/fearless_simd) veqetandin û vegerandina komî ya bitên jorîn û jêrîn bilez dike.

Ji bo senaryoyên rêzika tamên rêzkirî yên cih-hestiyar wekî indeksên ofseta blokkên SST û lîsteyên berevajî, guncaw e.

${ ./bench.md }

## Taybetmendî

- Rêzika bitan a kompakt a bitên jêrîn û nexşeya bitan a yekîneyî ya bitên jorîn bi hev re tên hilanîn; cihê bikaranînê nêzî sînorê jêrîn ê teoriya agahiyê ye.
- Indeksên `select1` bi awayekî rêkûpêk tên nimûnekirin; piştgirî dide xwendina rasthatî ya di dema sabît de û lêgerîna bilez a paşverûyan.
- Formata serialîzasyonê hejmara sêhrî û piştrastkirina guhertoyê dihewîne; di qonaxa vekodkirinê de dirêjahî, bitên dagirtî, indeksên nimûneyê, sînorên zêdebûnê û monotonîkî bi tundî tên kontrolkirin.
- `EliasFanoRef` peyda dike ku byteên serialîzekirî rasterast deyn bike; tu veqetandina bîranînê ya zêde an daxwazên hevahengkirinê pêwîst nînin.
- Pêkanîna Rustê ya bi tevahî ewle, bêyî tu `unsafe`.

## Nîşandana bikaranînê

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Rêzika ofsetên monotonîk û ne-kêmbûyî ava bike, wekî cihên blokkên SST an lîsteyên berevajî.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Xwendina rasthatî û lêgerîna paşverûyan.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Xwendina rasthatî ya komî.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Rasterast ji byteên serialîzekirî dîtina bê-kopekirin ava bike.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Şiroveya navgînan

- `EliasFano`: Struktura kodkirin û vekodkirinê ya ku xwediyê depokirina bingehîn e; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` peyda dike.
- `EliasFanoRef`: Dîtina tenê-xwendinê ya bê-kopekirin e ku li ser byteên serialîzekirî an `EliasFano` ava dibe; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` peyda dike.
- `Iter`: Iteratorek ku hemû nirxan bi rêzê derbas dike û `Iterator` û `ExactSizeIterator` pêk tîne.
- `Error`: Enumerasyona xeletiyê ya ku dema kodkirin an piştrastkirin têk diçe tê vegerandin; `Display` û `core::error::Error` pêk tîne.
