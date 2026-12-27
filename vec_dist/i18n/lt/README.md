# vec_dist

Daugiaplokštinė vektorizuotų operatorių biblioteka, skirta vektorinei paieškai ir atstumų skaičiavimui duomenų bazėse, visiškai saugiai įgyvendinta Rust kalba ir palaikanti `no_std`. Pasitelkiant [fearless_simd](https://crates.io/crates/fearless_simd) spartinami suvedamųjų skaičių ir nulinio kopijavimo mažojo pabaigos baitų skilčių atstumo branduolio funkcijos, taip pat teikiami be matricų veikiantys spartieji Walsho–Adamaro transformavimo metodai ir vieno bito dvinarės kvantavimo įvertis.

## Savybės

- Atstumo branduolio funkcijos: apima Manhatano atstumą, kvadratinį Euklido atstumą, Euklido atstumą, skaliarinę sandaugą, kosinuso atstumą ir Euklido normą, taip pat teikia nulinio kopijavimo versijas, tiesiogiai skaitančias mažojo pabaigos baitų skilčius
- Be matricų veikiantis ortogonalusis sukimasis: `fwht_in_place` su vektorizuotomis drugelio operacijomis vietoje atlieka normalizuotą spartųjį Walsho–Adamaro transformavimą
- Vieno bito dvinarė kvantavimas: `BinaryQuantizer` ir `BinaryCode` derina deterministinį ženklo apvertimą bei ortogonalųjį sukimąsi, kad suspaustų aukšto matmenų vektorius ir pateiktų nenukreiptas skaliarinės sandaugos bei kvadratinio Euklido atstumo vertes
- Įgyvendinimas be nė vieno `unsafe`, palaikantis `no_std` kartu su `alloc`

## Naudojimo pavyzdys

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

  // Vieno bito dvinarės kvantavimo įvertis, grindžiamas be matricų veikiančiu ortogonaluoju sukimusi.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Sąsajų aprašymas

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: skilių vektoriams skirtos atstumo funkcijos
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: nulinio kopijavimo atstumo funkcijos mažojo pabaigos pirminiams baitų skiliams
- `fwht_in_place`: vietoje atliekamas normalizuotas spartusis Walsho–Adamaro transformavimas
- `BinaryQuantizer` ir `BinaryCode`: vieno bito kvantavimo kodavimo ir vertinimo sąsajos
- `Error`: matmenų neatitikimo, netinkamo baitų ilgio ir tuščio vektoriaus klaidų pervardis
