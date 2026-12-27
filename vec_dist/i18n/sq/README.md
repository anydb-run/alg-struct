# vec_dist

Librari operatorësh vektorizues ndërplatformë për kërkim vektorial dhe llogaritje distancash në baza të dhënash, me implementim të pastër në Rust të sigurt dhe mbështetje për `no_std`. Përmes [fearless_simd](https://crates.io/crates/fearless_simd), përshpejton funksionet bërthamore të distancës për numra me presje lundruese dhe feta bajtesh me renditje të vogël pa kopjim, dhe ofron transformim të shpejtë Walsh-Adamar pa matrica si dhe vlerësues për kuantizim dyvleror me një bit.

## Veçoritë

- Funksione bërthamore distancash: mbulojnë distancën Manhattan, distancën ekatërore katruar, distancën ekatërore, produktin skalor, distancën kosinore dhe normën e dytë, duke ofruar njëkohësisht versione pa kopjim që lexojnë drejtpërdrejt feta bajtesh me renditje të vogël
- Rrotullim ortogonal pa matrica: `fwht_in_place` përdor operacione fluturake të vektorizuara për të kryer në vend transformimin e shpejtë normalizuar Walsh-Adamar
- Kuantizim dyvleror me një bit: `BinaryQuantizer` dhe `BinaryCode` kombinojnë përmbysje të përcaktuar të shenjës me rrotullim ortogonal për të kompresuar vektorë me dimensione të larta, duke ofruar vlerësime të pandryshuara të produktit skalor dhe të distancës ekatërore katruar
- Implementim pa asnjë `unsafe`, mbështet `no_std` dhe `alloc`

## Shembull përdorimi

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

  // Vlerësim me kuantizim dyvleror me një bit, i bazuar në rrotullim ortogonal pa matrica.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Përshkrimi i ndërfaqeve

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funksione distancash për feta vektorësh
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funksione distancash pa kopjim për feta të përpunuara si bajtesh me renditje të vogël
- `fwht_in_place`: transformim i shpejtë normalizuar Walsh-Adamar, i kryer në vend
- `BinaryQuantizer` dhe `BinaryCode`: ndërfaqe për kodim dhe vlerësim me kuantizim me një bit
- `Error`: enumerim i gabimeve për papërputhje dimensionesh, gjatësi të pavlefshme bajtesh dhe vektorë bosh
