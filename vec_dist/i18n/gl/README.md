# vec_dist

Biblioteca de operadores de vectorización multiplataforma para a recuperación vectorial e o cálculo de distancias en bases de datos, implementada integramente en Rust seguro e compatible con `no_std`. Acelera mediante [fearless_simd](https://crates.io/crates/fearless_simd) as funcións núcleo de distancia para punto flotante e para fatias de bytes little-endian sen copia, e ofrece unha transformada rápida de Walsh-Adama sen matrices e un estimador de cuantización binaria dun bit.

## Características

- Funcións núcleo de distancia: abranguen a distancia de Manhattan, a distancia euclidiana ao cadrado, a distancia euclidiana, o produto interno, a distancia coseno e a norma L2; tamén ofrecen versións sen copia que leen directamente fatias de bytes little-endian.
- Rotación ortogonal sen matrices: `fwht_in_place` realiza in situ a transformada rápida de Walsh-Adama normalizada mediante operacións mariposa vectorizadas.
- Cuantización binaria dun bit: `BinaryQuantizer` e `BinaryCode` combinan a inversión determinista de signos e a rotación ortogonal para comprimir vectores de alta dimensión, proporcionando estimacións non sesgadas do produto interno e da distancia euclidiana ao cadrado.
- Implementación sen ningún `unsafe`, compatible con `no_std` e `alloc`.

## Exemplo de uso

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

  // Estimación mediante cuantización binaria dun bit baseada na rotación ortogonal sen matrices.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Descrición das interfaces

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funcións de distancia para vectores representados como fatias.
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funcións de distancia sen copia para fatias brutas de bytes little-endian.
- `fwht_in_place`: transformada rápida de Walsh-Adama normalizada realizada in situ.
- `BinaryQuantizer` e `BinaryCode`: interfaces para a codificación e a estimación mediante cuantización dun bit.
- `Error`: enumeración de erros por dimensións incompatibles, lonxitude de bytes non válida ou vector baleiro.
