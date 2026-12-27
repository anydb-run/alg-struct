# vec_dist

Plattformübergreifende Bibliothek vektorisierter Operatoren für die vektorbasierte Suche und Distanzberechnung in Datenbanken, rein in sicherem Rust implementiert und mit `no_std`-Unterstützung. Mithilfe von [fearless_simd](https://crates.io/crates/fearless_simd) werden Gleitkomma- und Zero-Copy-Little-Endian

## Funktionen

- Distanzkernel: Deckt Manhattan-Distanz, quadrierte euklidische Distanz, euklidische Distanz, inneres Produkt, Kosinusdistanz und L2-Norm ab; zusätzlich Zero-Copy-Versionen für direktes Lesen von Little-Endian-Byte-Slices
- Matrixfreie orthogonale Rotation: `fwht_in_place` führt die normalisierte schnelle Walsh-Hadamard-Transformation mithilfe vektorisierter Butterfly-Operationen in-place durch
- Ein-Bit-Binärquantisierung: `BinaryQuantizer` und `BinaryCode` kombinieren deterministische Vorzeichenumkehr mit orthogonaler Rotation, um hochdimensionale Vektoren zu komprimieren, und liefern unverzerrte Schätzungen für inneres Produkt und quadrierte euklidische Distanz
- Zero-`unsafe`-Implementierung, unterstützt `no_std` und `alloc`

## Anwendungsbeispiel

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

  // Ein-Bit-Binärquantisierungsschätzung auf Basis der matrixfreien orthogonalen Rotation.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Schnittstellendokumentation

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: Distanzfunktionen für Slice-Vektoren
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: Zero-Copy-Distanzfunktionen für Little-Endian-Rohbyte-Slices
- `fwht_in_place`: Normalisierte schnelle Walsh-Hadamard-Transformation in-place
- `BinaryQuantizer` und `BinaryCode`: Schnittstellen für Ein-Bit-Quantisierung, Kodierung und Schätzung
- `Error`: Fehleraufzählung für Dimensionsinkompatibilität, ungültige Bytelänge und leere Vektoren
