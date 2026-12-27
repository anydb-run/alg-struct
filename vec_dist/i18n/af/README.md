# vec_dist

'n Platformoorskakelende vektoriseringsoperatorbibliotheek vir vektorsoektogte en databasisafstandsberekeninge, volledig in veilige Rust geïmplementeer met `no_std`-ondersteuning. Dit gebruik [fearless_simd](https://crates.io/crates/fearless_simd) om dryfpunt- en nul-kopieer-le-endian-baieslykse-afstandskernfunksies te versnel, en bied 'n matriksvrye vinnige Walsh-Hadamard-transformasie en 'n eenbit-binêre kwantiseringskattingsmodule.

## Kenmerke

- Afstandskernfunksies: dek Manhattan-afstand, kwadratiese Euklidiese afstand, Euklidiese afstand, inproduk, kosinusafstand en die tweede norm, met nul-kopieerweergawes wat le-endian-baieslykse direk lees
- Matriksvrye ortogonale rotasie: `fwht_in_place` gebruik vektoriseerde vlinderbewerkings om die genormaliseerde vinnige Walsh-Hadamard-transformasie ter plekke uit te voer
- Eenbit-binêre kwantisering: `BinaryQuantizer` en `BinaryCode` kombineer deterministiese tekenomkering met ortogonale rotasie om hoë-dimensionele vektore saam te pers, en bied onverkregte skattings van die inproduk en kwadratiese Euklidiese afstand
- Nul `unsafe`-aanroepe, met ondersteuning vir `no_std` plus `alloc`

## Gebruikdemo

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

  // Eenbit-binêre kwantiseringskattings gebaseer op matriksvrye ortogonale rotasie.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Koppelvlakopsomming

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: slyksvektor-afstandfunksies
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: nul-kopieer-afstandfunksies vir le-endian-ruwe-baieslykse
- `fwht_in_place`: genormaliseerde vinnige Walsh-Hadamard-transformasie ter plekke
- `BinaryQuantizer` en `BinaryCode`: koppelvlakke vir eenbit-kwantiseringskodeerding en -skattings
- `Error`: foute-opsomming vir nie-ooreenstemmende dimensies, ongeldige baailengtes en leë vektore
