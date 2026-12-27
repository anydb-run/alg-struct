# vec_dist

Plattformuavhengig bibliotek for vektoroperatorer til vektorbasert søk og avstandsregning i databaser. Implementert i trygt Rust uten `unsafe`, med støtte for `no_std`. Bruker [fearless_simd](https://crates.io/crates/fearless_simd) for å akselerere avstandskjernefunksjoner for flyttall og nullkopierte little-endian bytebiter, og tilbyr en matrisefri rask Walsh–Hadamard-transformasjon samt en énbiters binær kvantiseringsestimator.

## Funksjoner

- Avstandskjernefunksjoner: Dekker Manhattan-avstand, kvadratisk euklidisk avstand, euklidisk avstand, skalarprodukt, cosinusavstand og euklidisk norm, samt nullkopierte versjoner som leser little-endian bytebiter direkte
- Matrisefri ortogonal rotasjon: `fwht_in_place` utfører en normalisert rask Walsh–Hadamard-transformasjon på stedet ved hjelp av vektoriserte sommerfugloperasjoner
- Énbiters binær kvantisering: `BinaryQuantizer` og `BinaryCode` kombinerer deterministisk fortegnsvending med ortogonal rotasjon for å komprimere høydimensjonale vektorer, og gir uvridde estimater av skalarproduktet og den kvadratiske euklidiske avstanden
- Null `unsafe`-implementasjon, med støtte for `no_std` pluss `alloc`

## Brukseksempel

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

  // Énbiters binær kvantiseringsestimert basert på matrisefri ortogonal rotasjon.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Grensesnittbeskrivelse

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: Avstandsfunksjoner for vektorbiter
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: Nullkopierte avstandsfunksjoner for rå little-endian bytebiter
- `fwht_in_place`: Normalisert rask Walsh–Hadamard-transformasjon på stedet
- `BinaryQuantizer` og `BinaryCode`: Grensesnitt for énbiters kvantiseringskoding og estimering
- `Error`: Feilenum for dimensjonsmismatch, ugyldig bytelengde og tomme vektorer
