# vec_dist

Pārplatformu vektorizētu operatoru bibliotēka vektoru meklēšanai un datubāzu attālumu aprēķiniem; pilnībā droša Rust implementācija ar `no_std` atbalstu. Izmantojot [fearless_simd](https://crates.io/crates/fearless_simd), paātrina peldošā komata un bezkopēšanas little-endian baitu šķēļu attāluma kodolfunkcijas, kā arī nodrošina bezmatricas ātro Volša–Adāma transformāciju un viena bita binārās kvantēšanas novērtētāju.

## Iespējas

- Attāluma kodolfunkcijas: aptver Manhetenas attālumu, Eiklīda attāluma kvadrātu, Eiklīda attālumu, skalāro reizinājumu, kosinusa attālumu un Eiklīda normu, kā arī nodrošina bezkopēšanas versijas, kas tieši lasa little-endian baitu šķēļus
- Bezmatricas ortogonālā rotācija: `fwht_in_place` ar vektorizētām tauriņveida operācijām vietas režīmā veic normalizētu ātro Volša–Adāma transformāciju
- Viena bita binārā kvantēšana: `BinaryQuantizer` un `BinaryCode` apvieno deterministisku zīmju apgriešanu ar ortogonālo rotāciju, lai saspiestu augstdimensionālus vektorus, un nodrošina nesaturētu skalārā reizinājuma un Eiklīda attāluma kvadrāta novērtējumu
- Implementācija bez `unsafe` blokiem, atbalsta `no_std` kopā ar `alloc`

## Lietošanas piemērs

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

  // Viena bita binārās kvantēšanas novērtējums, pamatojoties uz bezmatricas ortogonālo rotāciju.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Saskarnes apraksts

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: vektoru attāluma funkcijas šķēļiem
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: bezkopēšanas attāluma funkcijas little-endian izejas baitu šķēļiem
- `fwht_in_place`: vietas režīmā veicama normalizēta ātrā Volša–Adāma transformācija
- `BinaryQuantizer` un `BinaryCode`: viena bita kvantēšanas kodēšanas un novērtēšanas saskarnes
- `Error`: kļūdu uzskaitījums par neatbilstošām dimensijām, nelikumīgu baitu garumu un tukšiem vektoriem
