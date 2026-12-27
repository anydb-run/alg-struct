# vec_dist

Platformtransversala vektoriga operatorbiblioteko por vektorserĉado kaj datumbaza distancokalkulado, plene sekura Rust-realigo subtenanta `no_std`. Per [fearless_simd](https://crates.io/crates/fearless_simd) ĝi akcelas flosajn distanckernojn kaj nulkopiajn malgrand-endianaj bajtajn tranĉaĵajn distanckernojn, kaj ofertas senmatrican rapidan Walsh-Hadamard-an transformon kaj unubitbinan kvantizan taksilon.

## Trajtoj

- Distanckernoj: kovras manhatan distancon, kvadratan eŭklidan distancon, eŭklidan distancon, skalaran produkton, kosinan distancon kaj duan normon, kaj ankaŭ ofertas nulkopiajn versiojn, kiuj rekte legas malgrand-endianajn bajtajn tranĉaĵojn
- Senmatrica ortogonala rotacio: `fwht_in_place` per vektorigitaj flugilaj operacioj surloke plenumas normaligitan rapidan Walsh-Hadamard-an transformon
- Unubitbina kvantizado: `BinaryQuantizer` kaj `BinaryCode` kombinas determinisman signan inversion kaj ortogonalan rotacion por kunpremi alt-dimensiajn vektorojn, kaj ofertas senbiasajn taksojn de skalaraj produktoj kaj kvadrataj eŭklidaj distancoj
- Realigo kun nulo `unsafe`, subtenanta `no_std` plus `alloc`

## Ekzemplo de uzo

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

  // Unubitbina kvantiza takso bazita sur senmatrica ortogonala rotacio.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Interfaca priskribo

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: distanckernoj por tranĉaĵaj vektoroj
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: nulkopiaj distanckernoj por malgrand-endianaj krudaj bajtaj tranĉaĵoj
- `fwht_in_place`: surloka normaligita rapida Walsh-Hadamard-a transformo
- `BinaryQuantizer` kaj `BinaryCode`: interfacoj por unubitkvantiza kodado kaj takso
- `Error`: erara enumeracio por dimensia nekonformeco, nevalida bajta longo kaj malplena vektoro
