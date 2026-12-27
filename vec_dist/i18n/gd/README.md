# vec_dist

Leabharlann ghnìomhaichean vectorach a-mhàin-ioma-àrd-ùrlair airson rannsachadh vectorach agus àireamhachadh astair ann am bunacharan-dàta, air a cur an gnìomh gu tur ann an Rust sàbhailte agus a' toirt taic do `no_std`. Le cuideachadh bho [fearless_simd](https://crates.io/crates/fearless_simd), luathaichear gnìomhan-cridhe astair airson àireamhan deich-àiteach agus sleamhnadan bhìodhach little-endian gun lethbhreac, agus thèid cruth-atharrachadh Walsh–Hadamard luath gun mhaitris cuideachd ri tuairmseadair vectorachaidh dà-chumhachdach aon-bit a thoirt seachad.

## Feartan

- Gnìomhan-cridhe astair: a' còmhdach astar Manhattan, astar Euclideach ceàrnagach, astar Euclideach, toradh taobhach, astar cosain agus norm L2, a bharrachd air dreachan gun lethbhreac a leughas sleamhnadan bhìodhach little-endian gu dìreach
- Rothlachadh ortaganach gun mhaitris: bidh `fwht_in_place` a' cleachdadh obrachaidhean deamhain vectorach gus cruth-atharrachadh Walsh–Hadamard luath normalaichte a choileanadh in-situ
- Vectorachadh dà-chumhachdach aon-bit: bidh `BinaryQuantizer` còmhla ri `BinaryCode` a' dhlùthachadh vectoran àrd-mheudach le cuideachadh bho fhloic soidhne cinnteach agus rothlachadh ortaganach, a' toirt seachad tuairmsean neo-chlaon airson toradh taobhach agus astar Euclideach ceàrnagach
- Cur an gnìomh le `unsafe` neoni, a' toirt taic do `no_std` còmhla ri `alloc`

## Demo cleachdaidh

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

  // Tuairmse vectorachaidh dà-chumhachdach aon-bit stèidhichte air rothlachadh ortaganach gun mhaitris.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Mìneachadh nan eadar-aghaidhean

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: gnìomhan astair airson vectoran ann an sleamhnaidhean
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: gnìomhan astair gun lethbhreac airson sleamhnadan bhìodhach tùsail little-endian
- `fwht_in_place`: cruth-atharrachadh Walsh–Hadamard luath normalaichte in-situ
- `BinaryQuantizer` agus `BinaryCode`: eadar-aghaidhean airson còdachadh agus tuairmseadh vectorachaidh aon-bit
- `Error`: enum mearachd airson co-dhèimhead neo-chofhurtail, fad bhìodhach mì-laghail agus vector falamh
