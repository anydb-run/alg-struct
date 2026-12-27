# eliasfano

Leabharlann dhùmha co-dhèanta is is-decodeadhaiche Elias-Fano airson sreathadh `u64` neo-ghasach, a' cur taic ri `no_std` agus seallaidhean emairt gun chopaig, agus a' luathachadh sgaradh is ath-chruinneachadh nan bithean àrda is ìosal tro [fearless_simd](https://crates.io/crates/fearless_simd) airson obair-buidhne.

Airson sreathaidhean slàn-àireamhan òrdaichte far a bheil àite cudromach, leithid inearrs aiseach blocaichean SST no liostaichean tuairisgeul.

${ ./bench.md }

## Feartan

- Stòradh bithean ìosal ann an cruth aonair is bitmap aon-air airson nan bithean àrda, a' tighinn gu bhith faisg air crìoch as ìsle na teòiridh fiosrachaidh
- Samplachd chearrraich air `select1` inearrs, a' toirt taic do leughadh air thuaiream ann an àm cunbhalach is lorg luath ath-lorg
- Foirm chòdaichte le àireamha dhraoidheil is dearbhadh tional, le dearbhadh teann air fad, bithean lìonaidh, inearrsan samplachaidh, crìochan-thar-àir, agus neo-ghasachd
- A' toirt `EliasFanoRef` a' cur a-steach dìreach air na baidh chòdaichte, gun chosgais cuimhne a bharrachd is gun riatanachdan cothromachaidh
- Càraich Rust sàbhailte gun samhla, gun `unsafe`

## Sealladh cleachd

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Tog sreath aiseach neo-ghasach, leithid suidheachadh blocaichean SST no liostaichean tuairisgeul.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Leughadh air thuaiream is lorg ath-lorg.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Leughadh air thuaiream ann an buidheann.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Tog sealladh gun chopaig dìreach bho bhaids chòdaichte.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Mìneachadh eadar-aghaidh

- `EliasFano`: structar co-dhèanta is is-decodeadhaiche le stòradh-bunait aige fhèin, a' toirt `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: sealladh a-mhàin-lughdachaidh gun chopaig stèidhichte air baidh chòdaichte no `EliasFano`, a' toirt `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: iteair a' siubhal tro gach luach ann an òrdugh, a' cur an gnìomh `Iterator` is `ExactSizeIterator`
- `Error`: enum mearachd a thairn nuair a dh'fhaillig co-dhèantachd no dearbhadh, a' cur an gnìomh `Display` is `core::error::Error`
