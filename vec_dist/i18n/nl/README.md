# vec_dist

Een cross-platform bibliotheek met vectorisatie van operators voor vectorretrieval en afstandscomputatie in databases, met een zuiver veilige Rust-implementatie en `no_std`-ondersteuning. Versnelt via [fearless_simd](https://crates.io/crates/fearless_simd) de floating-point- en zero-copy little-endian byteslice-afstandskernel-functies, en biedt een matrixvrije snelle Walsh-Hadamard-transformatie en een één-bits binaire quantisatieschatser.

## Eigenschappen

- Afstandskernel-functies: dekken Manhattan-afstand, kwadraat-euclidische afstand, euclidische afstand, inwendig product, cosinusafstand en norm-2, met zero-copy-versies die little-endian byteslices direct lezen
- Matrixvrije orthogonale rotatie: `fwht_in_place` voert een genormaliseerde snelle Walsh-Hadamard-transformatie in-place uit met vectorisatie van butterfly-operaties
- Eén-bits binaire quantisatie: `BinaryQuantizer` en `BinaryCode` comprimeren hoogdimensionale vectoren met deterministische tekensomkering en orthogonale rotatie, en leveren onbevooroordeelde schattingen van het inwendig product en de kwadraat-euclidische afstand
- Implementatie zonder `unsafe`, met ondersteuning voor `no_std` met `alloc`

## Gebruiksvoorbeeld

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

  // Eén-bits binaire quantisatieschatting op basis van matrixvrije orthogonale rotatie.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Interfacebeschrijving

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: slice-afstandsfuncties voor vectoren
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: zero-copy-afstandsfuncties voor ruwe little-endian byteslices
- `fwht_in_place`: in-place genormaliseerde snelle Walsh-Hadamard-transformatie
- `BinaryQuantizer` en `BinaryCode`: interfaces voor één-bits quantisatiecodering en -schatting
- `Error`: foutenum voor dimensiemismatch, ongeldige byte-lengte en lege vectoren
