# vec_dist

Isang cross-platform na vectorized operator library para sa vector retrieval at distance computation sa database, na ganap na isinulat sa ligtas na Rust at sumusuporta sa `no_std`. Ginagamit ang [fearless_simd](https://crates.io/crates/fearless_simd) upang pabilisan ang mga floating-point at zero-copy little-endian byte slice distance kernel function, at nag-aalok din ng matrix-free na mabilis na Walsh-Hadamard transform at one-bit binary quantization estimator.

## Mga Tampok

- Distance kernel function: sumasaklaw ang Manhattan distance, squared Euclidean distance, Euclidean distance, inner product, cosine distance, at L2 norm, kasama ang zero-copy na bersyon na direktang nababasa ang little-endian byte slice
- Matrix-free na orthogonal rotation: ginagamit ng `fwht_in_place` ang vectorized butterfly operation upang isagawa sa lugar ang normalized na mabilis na Walsh-Hadamard transform
- One-bit binary quantization: pinagsasama ng `BinaryQuantizer` at `BinaryCode` ang deterministic na sign flipping at orthogonal rotation upang i-compress ang mga high-dimensional na vector, at nagbibigay ng unbiased estimation para sa inner product at squared Euclidean distance
- Implementasyong walang `unsafe`, sumusuporta sa `no_std` na may kasamang `alloc`

## Halimbawa ng Paggamit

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

  // Unbiased estimation batay sa one-bit binary quantization gamit ang matrix-free na orthogonal rotation.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Paliwanag sa API

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: mga slice vector distance function
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: zero-copy distance function para sa raw little-endian byte slice
- `fwht_in_place`: sa-lugar na normalized na mabilis na Walsh-Hadamard transform
- `BinaryQuantizer` at `BinaryCode`: interface para sa one-bit quantization encoding at estimation
- `Error`: error enum para sa hindi tugmaang dimensyon, ilegal na haba ng byte, at walang-laman na vector
