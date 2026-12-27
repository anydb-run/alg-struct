# vec_dist

Biblioteca d'operadors vectoritzats multiplataforma per a la recuperació vectorial i el càlcul de distàncies en bases de dades, implementada íntegrament en Rust segur i compatible amb `no_std`. Acelera les funcions nucli de distància per a nombres reals i talls de bytes little-endian sense còpia mitjançant [fearless_simd](https://crates.io/crates/fearless_simd), i ofereix una transformada ràpida de Walsh-Adàmar sense matrius i un estimador de quantització binària d'un bit.

## Característiques

- Funcions nucli de distància: cobreixen la distància de Manhattan, la distància euclidiana al quadrat, la distància euclidiana, el producte escalar, la distància cosinus i la norma euclidiana, i inclouen versions sense còpia que llegeixen directament talls de bytes little-endian
- Rotació ortogonal sense matrius: `fwht_in_place` utilitza operacions vectoritzades de papallona per realitzar in situ una transformada ràpida de Walsh-Adàmar normalitzada
- Quantització binària d'un bit: `BinaryQuantizer` i `BinaryCode` combinen l'inversió determinista de signes amb una rotació ortogonal per comprimir vectors de dimensió alta, i ofereixen estimacions sense biaix del producte escalar i de la distància euclidiana al quadrat
- Implementació sense cap `unsafe`, compatible amb `no_std` i `alloc`

## Demostració d'ús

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

  // Estimació mitjançant quantització binària d'un bit basada en la rotació ortogonal sense matrius.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Descripció de les interfícies

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funcions de distància per a vectors en forma de tall
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funcions de distància sense còpia per a talls de bytes bruts little-endian
- `fwht_in_place`: transformada ràpida de Walsh-Adàmar normalitzada in situ
- `BinaryQuantizer` i `BinaryCode`: interfícies de codificació i estimació per quantització d'un bit
- `Error`: enumeració d'errors per a dimensions incompatibles, longitud de bytes no vàlida i vectors buits
