# vec_dist

Et tværsplatforms-bibliotek med vektoriserede operatorer til vektorsøgning og afstandsudregning i databaser, implementeret udelukkende i sikkert Rust med støtte til `no_std`. Med [fearless_simd](https://crates.io/crates/fearless_simd) accelereres distancekernetilfælde for flydende tal og zero-copy little-endian bytesnits, og der tilbydes en hurtig Walsh-Hadamard-transform uden matricer samt en 1-bit binær kvantiserings-estimator.

## Funktioner

- Afstandskernetilfælde: dækker Manhattan-afstand, kvadratisk euklidisk afstand, euklidisk afstand, indre produkt, cosinus-afstand og 2-norm, samt zero-copy-versioner, der læser little-endian bytesnits direkte
- Ortogonal rotation uden matricer: `fwht_in_place` udfører en normaliseret hurtig Walsh-Hadamard-transform in-place ved hjælp af vektoriserede sommerfugleoperationer
- 1-bit binær kvantisering: `BinaryQuantizer` og `BinaryCode` kombinerer deterministisk fortegnsvending med ortogonal rotation for at komprimere højdimensionale vektorer og giver unbiased estimater af indre produkt og kvadratisk euklidisk afstand
- 0 `unsafe`-implementering, understøtter `no_std` med `alloc`

## Brugsdemo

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

  // 1-bit binær kvantiserings-estimering baseret på ortogonal rotation uden matricer.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Grænsefladebeskrivelse

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: afstandsfunktioner for vektorsnits
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: zero-copy afstandsfunktioner for rå little-endian bytesnits
- `fwht_in_place`: normaliseret hurtig Walsh-Hadamard-transform in-place
- `BinaryQuantizer` og `BinaryCode`: grænseflader til 1-bit kvantiseringskodning og -estimering
- `Error`: enum for fejl ved dimensionmismatch, ugyldig bytelængde og tom vektor
