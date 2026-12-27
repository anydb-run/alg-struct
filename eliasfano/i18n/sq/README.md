# eliasfano

Biblioteke kompakte për kodim dhe dekodim Elias-Fano, e orientuar ndaj sekuencave monotone jo-zbritëse të `u64`, me mbështetje për `no_std` dhe pamje huazuese pa kopjim, si dhe me përshpejtim të ndarjes dhe rikujtimit masiv të bitëve të lartë e të ulët përmes [fearless_simd](https://crates.io/crates/fearless_simd).

E përshtatshme për skenarë me ndjeshmëri ndaj hapësirës me sekuencat e renditura të numrave të plotë, si indekset e zhvendosjeve të blloqeve SST dhe listat e përmbysura.

${ ./bench.md }

## Karakteristika

- Ruajtje kombinuese e vektorit kompakt bitësh të bitëve të ulët dhe pamjes bitore me kodim unar të bitëve të lartë, me hapësirë pranë kufirit të poshtëm të teorisë së informacionit
- Indeksim me përzgjedhje periodike `select1`, që mbështet leximin rastësor në kohë konstante dhe kërkimin e shpejtë të pasuesit
- Format i serializuar me numër magjik dhe verifikim versioni; gjatë fazës së dekodimit verifikohen rreptësisht gjatësia, bitët e mbushjes, indekset e kampionimit, kufijtë e mbipopullimit dhe monotoniteti
- Ofron `EliasFanoRef` për të huazuar drejtpërdrejt bajtet e serializuara, pa alokim shtesë memorie dhe pa kërkesa për rreshtim
- Implementim plotësisht i sigurt në Rust, pa asnjë `unsafe`

## Shembull përdorimi

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Ndërtoni një sekuencë monotone jo-zbritëse zhvendosjesh, si pozicionet e blloqeve SST ose listat e përmbysura.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Lexim rastësor dhe kërkim i pasuesit.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Lexim masiv rastësor.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Krijoni drejtpërdrejt një pamje pa kopjim nga bajtet e serializuara.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Përshkrimi i ndërfaqes

- `EliasFano`: Strukturë kodimi dhe dekodimi me ruajtje bazë, që ofron `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Pamje vetëm-lexuese pa kopjim, e bazuar në bajtet e serializuara ose në `EliasFano`, që ofron `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Iterues që përshkon sipas rendit të gjitha vlerat, i cili implementon `Iterator` dhe `ExactSizeIterator`
- `Error`: Enumerim gabimesh që kthehet kur kodimi ose verifikimi dështon, i cili implementon `Display` dhe `core::error::Error`
