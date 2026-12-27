# vec_dist

En plattformsoberoende bibliotek för vektoroperatorer, avsett för vektorsökning och avståndsberäkningar i databaser, helt implementerat i säkert Rust med stöd för `no_std`. Med [fearless_simd](https://crates.io/crates/fearless_simd) accelereras kärnfunktioner för avstånd mellan flyttal och nollkopierade little-endian-bytesnitt, och biblioteket erbjuder dessutom en snabb, matrisfri Walsh–Hadamard-transform samt en estimatör för enbitskvantisering.

## Funktioner

- Avståndskärnfunktioner: täcker Manhattanavstånd, kvadratiskt euklidiskt avstånd, euklidiskt avstånd, inre produkt, cosinusavstånd och euklidisk norm, samt nollkopierade versioner som läser little-endian-bytesnitt direkt.
- Matrisfri ortogonal rotation: `fwht_in_place` utför en normaliserad, snabb Walsh–Hadamard-transform in situ med vektoriserade fjärilsoperationer.
- Enbitskvantisering: `BinaryQuantizer` och `BinaryCode` kombinerar deterministisk teckeninvertering med ortogonal rotation för att komprimera högdimensionella vektorer och ger väntevärdesriktiga estimat av inre produkt och kvadratiskt euklidiskt avstånd.
- Implementerad helt utan `unsafe`, med stöd för `no_std` plus `alloc`.

## Användningsexempel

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

  // Enbitskvantiserings-estim baserat på matrisfri ortogonal rotation.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Gränssnittsbeskrivning

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: avståndsfunktioner för vektorer i form av slices.
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: nollkopierade avståndsfunktioner för råa little-endian-bytesnitt.
- `fwht_in_place`: normaliserad, snabb Walsh–Hadamard-transform in situ.
- `BinaryQuantizer` och `BinaryCode`: gränssnitt för enbitskvantiseringskodning och estimering.
- `Error`: enum för fel vid dimensionsoverensstämmelse, ogiltig bytelängd och tomma vektorer.
