# vec_dist

Llyfrgell gweithredyddion fectoraidd amlbwrdd ar gyfer chwilio fector a chyfrifo pellteroedd cronfa ddata, wedi'i gweithredu'n grychion mewn Rust ddiogel ac yn cefnogi `no_std`. Gan ddefnyddio [fearless_simd](https://crates.io/crates/fearless_simd) i gyflymu ffwythiannau craidd pellter ar gyfer ffloatiau a thoriadau baidiau little-endian heb gopïo, ac yn darparu trawsffurfiad Walsh-Adama cyflym heb fatrics ynghyd ag amcangyfrifydd gwerthuso dau-fydded un-bit.

## Nodweddion

- Ffwythiannau craidd pellter: yn cwmpasu pellter Manhattan, pellter Ewclidaidd sgwâr, pellter Ewclidaidd, cynnyrch dot, pellter cosinws a norm Ewclidaidd, ac yn cynnig fersiynau heb gopïo sy'n darllen toriadau baidiau little-endian yn uniongyrchol
- Chwaraeon orthogonol heb fatrics: mae `fwht_in_place` yn defnyddio gweithrediadau teip piliodyn fectoraidd i gwblhau trawsffurfiad Walsh-Adama cyflym normaliedig yn ei le
- Gwerthuso dau-fydded un-bit: mae `BinaryQuantizer` a `BinaryCode` yn cyfuno gwrthdroi arwyddion pendant â chwaraeon orthogonol i gwasgu fectorau dimensiwn uchel, gan ddarparu amcangyfrifon di-bias ar gyfer cynnyrch dot a phellter Ewclidaidd sgwâr
- Gweithredu heb unrhyw `unsafe`, yn cefnogi `no_std` ynghyd ag `alloc`

## Dangos defnydd

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Amcangyfrif gwerthuso dau-fydded un-bit yn seiliedig ar chwaraeon orthogonol heb fatrics.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Esboniad o'r rhyngwynebau

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: ffwythiannau pellter ar gyfer fectorau mewn toriadau
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: ffwythiannau pellter heb gopïo ar gyfer toriadau baidiau gwreiddiol little-endian
- `fwht_in_place`: trawsffurfiad Walsh-Adama cyflym normaliedig yn ei le
- `BinaryQuantizer` a `BinaryCode`: rhyngwynebau codio ac amcangyfrif gwerthuso un-bit
- `Error`: enwm gwallau ar gyfer camgyd-dimensiynau, hyd baidiau anghyfreithlon a fectorau gwag
