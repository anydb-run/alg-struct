# vec_dist

O bibliotecă de operatori vectorizați cross-platform pentru căutarea vectorială și calculul distanțelor în baze de date, implementată integral în Rust sigur, compatibilă cu `no_std`. Utilizează [fearless_simd](https://crates.io/crates/fearless_simd) pentru a accelera funcțiile nucleu de distanță pentru virgulă mobilă și felii de bytes little-endian fără copiere, oferind totodată o transformare Walsh-Hadamard rapidă fără matrici și un estimator de cuantificare binară pe 1 bit.

## Caracteristici

- Funcții nucleu de distanță: acoperă distanța Manhattan, distanța euclidiană la pătrat, distanța euclidiană, produsul scalar, distanța cosinus și norma L2, oferind totodată versiuni fără copiere care citesc direct felii de bytes little-endian
- Rotație ortogonală fără matrici: `fwht_in_place` realizează in-place transformarea Walsh-Hadamard rapidă și normalizată prin operații butterfly vectorizate
- Cuantificare binară pe 1 bit: `BinaryQuantizer` și `BinaryCode` combină inversarea deterministă a semnelor cu rotația ortogonală pentru a comprima vectori de mari dimensiuni, oferind estimări nepărtinitoare ale produsului scalar și ale distanței euclidiene la pătrat
- Implementare fără `unsafe`, compatibilă cu `no_std` plus `alloc`

## Exemplu de utilizare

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

  // Estimare prin cuantificare binară pe 1 bit, bazată pe rotație ortogonală fără matrici.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Descrierea interfețelor

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funcții de distanță pentru vectori reprezentați ca felii
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funcții de distanță fără copiere pentru felii brute de bytes little-endian
- `fwht_in_place`: transformare Walsh-Hadamard rapidă, normalizată, realizată in-place
- `BinaryQuantizer` și `BinaryCode`: interfețe pentru codificare și estimare prin cuantificare pe 1 bit
- `Error`: enumerare pentru erori de neconcordanță a dimensiunilor, lungime invalidă a bytes și vectori goi
