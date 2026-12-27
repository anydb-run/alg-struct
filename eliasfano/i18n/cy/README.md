# eliasfano

Llyfrgell gyfannu a dadgyfannu Elias-Fano dwys ar gyfer cyfresi `u64` monotonig anghynyddol, sy'n cefnogi `no_std` a golwg benthygol heb gopïo, ac sy'n defnyddio [fearless_simd](https://crates.io/crates/fearless_simd) i gyflymu rhannu a hadalynu bitiau uchel ac isel mewn swmpiau.

Addas ar gyfer cyfresi cyfanrifeddol trefnedig sy'n sensitif i le, megis mynegai symudiadau blociau SST a rhestrau gwrthdro.

${ ./bench.md }

## Nodweddion

- Storio cyfunol o ffrwd isel-dwys a map bit uchel codiant uneddol, gyda gofod agos at isafswm damcaniaeth gwybodaeth
- Senglir mynegai `select1` yn rheolaidd, gan gefnogi darllen ar hap mewn amser cyson a chwiliadau ôl-ddilyniannol cyflym
- Mae'r fformat cyfannu yn cynnwys rhif hud a gwirio fersiwn; yn y cam dadgyfannu, gwirir hyd, bitiau llenwi, mynegai samplu, ffiniau gorlif a monotonigrwydd yn llym
- Mae'n darparu `EliasFanoRef` i fenthyg byteiau cyfannu yn uniongyrchol, heb alwocad gofod ychwanegol na gofynion aliniad
- Gweithrediad Rust diogel yn llwyr, heb unrhyw `unsafe`

## Dangosiad defnydd

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Adeiladu cyfres symudiadau monotonig anghynyddol, megis lleoliadau blociau SST neu restrau gwrthdro.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Darllen ar hap a chwiliadau ôl-ddilyniannol.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Darllen ar hap mewn swmpiau.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Adeiladu golwg heb gopïo yn uniongyrchol o ffeiliau cyfannu.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Esboniad o'r rhyngwyneb

- `EliasFano`: Strwythur cyfannu a dadgyfannu sy'n meddiannu'r storio sylfaenol, gan ddarparu `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Golwg darllen-unig heb gopïo, wedi'i seilio ar ffeiliau cyfannu neu `EliasFano`, gan ddarparu `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Iteradur sy'n treiddio'r holl werthoedd yn drefnus, gan gyflawni `Iterator` a `ExactSizeIterator`
- `Error`: Enwm gwall a ddychwelir pryd mae cyfannu neu wirio'n methu, gan gyflawni `Display` a `core::error::Error`
