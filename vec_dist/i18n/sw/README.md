# vec_dist

Maktaba ya viongozi wa vekta kwenye majukwaa mbalimbali, iliyoandikwa kwa Rust salama kabisa na inayounga mkono `no_std`, inayohudumia utafutaji wa vekta na kukokotoa umbali kwenye hifadhidata. Inatumia [fearless_simd](https://crates.io/crates/fearless_simd) kuboisha funksi za kiini za umbali za nukta-sababu na vipande vya byte vya little-endian bila kunakili data, huku ikitoa mabadiliko ya haraka ya Walsh-Hadamard yasiyotumia matriki na kikadiriaji cha uwekaji thamani ya viwango viwili wa biti moja.

## Sifa

- Fungsi za kiini za umbali: zinajumuisha umbali wa Manhattan, umbali wa Euklidi wa mraba, umbali wa Euklidi, zao la ndani, umbali wa kosaini na norma ya pili, pamoja na toleno lisilotaka kunakili data ambalo linasoma moja kwa moja vipande vya byte vya little-endian
- Mazunguko ya ortogonali yasiyotumia matriki: `fwht_in_place` hutumia operesheni za kibutafali zilizofanywa kwa vekta kukamilisha mabadiliko ya haraka ya Walsh-Hadamard yaliyosanifishwa ndani ya data yenyewe
- Uwekaji thamani ya viwango viwili wa biti moja: `BinaryQuantizer` na `BinaryCode` hushirikiana na kubadilisha alama kwa utaratibu pamoja na mazunguko ya ortogonali kunyoosha vekta zenye vipimo vingi, huku zikitoa makadirio yasiyo na upendeleo ya zao la ndani na umbali wa Euklidi wa mraba
- Utekelezaji usiokuwa na `unsafe` yoyote, wenye uwezo wa kuunga mkono `no_std` pamoja na `alloc`

## Mfano wa matumizi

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

  // Kikadiriaji cha uwekaji thamani ya viwango viwili wa biti moja kinachotegemea mazunguko ya ortogonali yasiyotumia matriki.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Maelezo ya vizio

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funksi za umbali za vekta za vipande
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funksi za umbali bila kunakili data za vipande vya byte vya asili vya little-endian
- `fwht_in_place`: mabadiliko ya haraka ya Walsh-Hadamard yaliyosanifishwa yanayofanywa ndani ya data yenyewe
- `BinaryQuantizer` na `BinaryCode`: vizio vya uandikishaji na ukadiriaji wa uwekaji thamani ya biti moja
- `Error`: orodha ya makosa ya kupotoka kwa vipimo, urefu usi halali wa byte na vekta tupu
