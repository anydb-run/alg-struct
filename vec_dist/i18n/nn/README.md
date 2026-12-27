# vec_dist

Plattformuavhengig bibliotek for vektoriserte operatorar for vektorsøking og avstandsrekning i databasar, med heilt tryg Rust-implementering og støtte for `no_std`. Med hjelp frå [fearless_simd](https://crates.io/crates/fearless_simd) akselererer kjernefunksjonar for flyttalsavstand og nullkopierte little-endian-bytestripar, og biblioteket tilbyr òg matrisefri rask Walsh–Hadamard-transformasjon og ein estimator for éinbitars binær kvantisering.

## Funksjonar

- Avstandskjerner: Dekkar Manhattan-avstand, kvadratisk euklidsk avstand, euklidsk avstand, skalarprodukt, cosinusavstand og L2-norm, samt nullkopierte versjonar som les little-endian-bytestripar direkte.
- Matrisefri ortogonal rotasjon: `fwht_in_place` nyttar vektoriserte sommerfugloperasjonar til å utføre normalisert rask Walsh–Hadamard-transformasjon på staden.
- Éinbitars binær kvantisering: `BinaryQuantizer` og `BinaryCode` kombinerer deterministisk forteiknsinvertering med ortogonal rotasjon for å komprimere høgdimensjonale vektorar og gir uforskjeve estimat av skalarprodukt og kvadratisk euklidsk avstand.
- Implementert utan `unsafe`, med støtte for `no_std` pluss `alloc`.

## Brukardøme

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

  // Estimering av éinbitars binær kvantisering basert på matrisefri ortogonal rotasjon.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Grensesnittskildring

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: Avstandsfunksjonar for vektorar som stripar.
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: Nullkopierte avstandsfunksjonar for rå little-endian-bytestripar.
- `fwht_in_place`: Normalisert rask Walsh–Hadamard-transformasjon på staden.
- `BinaryQuantizer` og `BinaryCode`: Grensesnitt for éinbitars kvantiseringskodering og estimering.
- `Error`: Feile-enum for dimensjonsmismatch, ugyldig bytelengd og tomme vektorar.
