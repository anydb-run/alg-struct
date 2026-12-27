# vec_dist

Bibliothèque d'opérateurs vectorisés multiplateforme pour la recherche vectorielle et le calcul de distances en base de données, implémentée en Rust entièrement sûr et compatible avec `no_std`. Grâce à [fearless_simd](https://crates.io/crates/fearless_simd), elle accélère les noyaux de distance pour les flottants et les tranches d'octets little-endian sans copie, et fournit une transformée de Walsh-Hadamard rapide sans matrice ainsi qu'un estimateur de quantification binaire à un bit.

## Fonctionnalités

- Noyaux de distance : couvrent la distance de Manhattan, la distance euclidienne au carré, la distance euclidienne, le produit scalaire, la distance cosinus et la norme L2, avec des versions sans copie lisant directement des tranches d'octets little-endian
- Rotation orthogonale sans matrice : `fwht_in_place` effectue in situ une transformée de Walsh-Hadamard rapide et normalisée à l'aide d'opérations papillon vectorisées
- Quantification binaire à un bit : `BinaryQuantizer` et `BinaryCode` combinent l'inversion déterministe de signe et la rotation orthogonale pour compresser des vecteurs de haute dimension, fournissant des estimations sans biais du produit scalaire et de la distance euclidienne au carré
- Implémentation sans `unsafe`, compatible avec `no_std` et `alloc`

## Exemple d'utilisation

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

  // Estimation par quantification binaire à un bit basée sur une rotation orthogonale sans matrice.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Description des interfaces

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32` : fonctions de distance entre vecteurs sous forme de tranches
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le` : fonctions de distance sans copie pour des tranches d'octets bruts little-endian
- `fwht_in_place` : transformée de Walsh-Hadamard rapide et normalisée effectuée in situ
- `BinaryQuantizer` et `BinaryCode` : interfaces de codage et d'estimation par quantification à un bit
- `Error` : énumération des erreurs correspondant à des dimensions incompatibles, à une longueur d'octet invalide ou à un vecteur vide
