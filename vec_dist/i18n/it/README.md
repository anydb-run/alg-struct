# vec_dist

Libreria di operatori vettorializzati cross-platform per la ricerca vettoriale e il calcolo delle distanze in database, implementata in Rust completamente sicura con supporto a `no_std`. Sfrutta [fearless_simd](https://crates.io/crates/fearless_simd) per accelerare i kernel di distanza a punto fluttuante e le slice di byte little-endian senza copia, e fornisce una Fast Walsh-Hadamard Transform senza matrice e uno stimatore di quantizzazione binaria a un bit.

## Caratteristiche

- Kernel di distanza: coprono distanza di Manhattan, distanza euclidea quadrata, distanza euclidea, prodotto scalare, distanza coseno e norma L2, con versioni senza copia che leggono direttamente slice di byte little-endian
- Rotazione ortogonale senza matrice: `fwht_in_place` completa la Fast Walsh-Hadamard Transform normalizzata in loco tramite operazioni butterfly vettorizzate
- Quantizzazione binaria a un bit: `BinaryQuantizer` e `BinaryCode` comprimono vettori ad alta dimensione combinando flip di segno deterministici e rotazione ortogonale, fornendo stime non distorte del prodotto scalare e della distanza euclidea quadrata
- Implementazione con zero `unsafe`, con supporto a `no_std` più `alloc`

## Demo d'uso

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

  // Stima di quantizzazione binaria a un bit basata su rotazione ortogonale senza matrice.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## API

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funzioni di distanza su slice di vettori
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funzioni di distanza senza copia su slice di byte grezzi little-endian
- `fwht_in_place`: Fast Walsh-Hadamard Transform normalizzata in loco
- `BinaryQuantizer` e `BinaryCode`: interfaccia di codifica e stima per quantizzazione a un bit
- `Error`: enum di errori per mismatch dimensionale, lunghezza byte non valida e vettori vuoti
