# vec_dist

Biblioteca de operadores vectorizados multiplataforma para búsqueda vectorial y cálculo de distancias en bases de datos, implementada íntegramente en Rust seguro y compatible con `no_std`. Acelera mediante [fearless_simd](https://crates.io/crates/fearless_simd) las funciones núcleo de distancia para punto flotante y cortes de bytes little-endian sin copia, y ofrece una transformada rápida de Walsh-Hadamard sin matrices y un estimador de cuantización binaria de 1 bit.

## Características

- Funciones núcleo de distancia: cubren la distancia de Manhattan, la distancia euclidiana al cuadrado, la distancia euclidiana, el producto interno, la distancia coseno y la norma L2; además, se ofrecen versiones sin copia que leen directamente cortes de bytes little-endian
- Rotación ortogonal sin matrices: `fwht_in_place` realiza in situ la transformada rápida de Walsh-Hadamard normalizada mediante operaciones mariposa vectorizadas
- Cuantización binaria de 1 bit: `BinaryQuantizer` y `BinaryCode` combinan el cambio de signo determinista con la rotación ortogonal para comprimir vectores de alta dimensión, y proporcionan estimaciones insesgadas del producto interno y la distancia euclidiana al cuadrado
- Implementación sin `unsafe`, compatible con `no_std` y `alloc`

## Ejemplo de uso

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

  // Estimación mediante cuantización binaria de 1 bit basada en rotación ortogonal sin matrices.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Descripción de la interfaz

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funciones de distancia para vectores representados como cortes
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funciones de distancia sin copia para cortes de bytes brutos little-endian
- `fwht_in_place`: transformada rápida de Walsh-Hadamard normalizada realizada in situ
- `BinaryQuantizer` y `BinaryCode`: interfaz de codificación y estimación mediante cuantización de 1 bit
- `Error`: enumeración de errores por dimensiones incompatibles, longitud de bytes no válida y vector vacío
