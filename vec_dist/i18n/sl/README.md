# vec_dist

Večplatformna knjižnica vektoriziranih operatorjev za vektorsko iskanje in izračun razdalj v podatkovnih bazah, v celoti varno implementirana v Rustu s podporo za `no_std`. S pomočjo [fearless_simd](https://crates.io/crates/fearless_simd) pospešuje jedrne funkcije za izračun razdalj s plavajočo vejico in brez kopiranja iz endijanskih bajtnih rezov ter zagotavlja hitro Walsh-Adamovo transformacijo brez matrik ter ocenjevalec za enobitsko binarno kvantizacijo.

## Značilnosti

- Jedrne funkcije za razdalje: zajemajo Manhattanovo razdaljo, kvadrat evklidske razdalje, evklidsko razdaljo, skalarni produkt, kosinusno razdaljo in drugo normo; hkrati zagotavljajo različice brez kopiranja, ki neposredno berejo endijanske bajtne reze
- Ortogonalna rotacija brez matrik: `fwht_in_place` z vektoriziranimi metuljastimi operacijami na mestu izvede normalizirano hitro Walsh-Adamovo transformacijo
- Enobitska binarna kvantizacija: `BinaryQuantizer` in `BinaryCode` s kombinacijo determinističnega obračanja predznaka in ortogonalne rotacije stisneta visokorazsežne vektorje ter zagotavljata nepristranske ocene skalarnega produkta in kvadrata evklidske razdalje
- Implementacija brez `unsafe`, podpira `no_std` skupaj z `alloc`

## Primer uporabe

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

  // Ocena z enobitsko binarno kvantizacijo na podlagi ortogonalne rotacije brez matrik.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Opis vmesnikov

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funkcije za izračun razdalj med vektorji v obliki rezov
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funkcije za izračun razdalj brez kopiranja iz izvirnih endijanskih bajtnih rezov
- `fwht_in_place`: normalizirana hitra Walsh-Adamova transformacija na mestu
- `BinaryQuantizer` in `BinaryCode`: vmesnika za enobitsko kvantizacijsko kodiranje in ocenjevanje
- `Error`: enumeracija za napake zaradi neujemanja dimenzij, neveljavne dolžine bajtov in praznih vektorjev
