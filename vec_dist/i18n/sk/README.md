# vec_dist

Multiplatformová knižnica vektorizačných operátorov určená na vektorové vyhľadávanie a výpočet vzdialeností v databázach, napísaná výlučne v bezpečnom Ruste a podporujúca `no_std`. Pomocou [fearless_simd](https://crates.io/crates/fearless_simd) urýchľuje jadrá na výpočet vzdialeností s plávajúcou čiarkou a bezkopírovacie little-endianové byte rezy a ponúka rýchlu Walshovovu–Adamarovu transformáciu bez matíc aj odhadovač jednobitovej binárnej kvantizácie.

## Funkcionality

- Jadrá na výpočet vzdialeností: zahŕňajú Manhattanovu vzdialenosť, štvorcovú euklidovskú vzdialenosť, euklidovskú vzdialenosť, skalárny súčin, kosínusovú vzdialenosť a euklidovskú normu; zároveň poskytujú bezkopírovacie verzie, ktoré priamo čítajú little-endianové byte rezy.
- Ortogonálna rotácia bez matíc: `fwht_in_place` pomocou vektorizovaných motýľových operácií vykoná normalizovanú rýchlu Walshovovu–Adamarovu transformáciu priamo na mieste.
- Jednobitová binárna kvantizácia: `BinaryQuantizer` a `BinaryCode` kombinujú deterministické obrátenie znamienka s ortogonálnou rotáciou na kompresiu vysokorozmerných vektorov a poskytujú neskreslené odhady skalárneho súčinu a štvorcovej euklidovskej vzdialenosti.
- Implementácia bez `unsafe`, s podporou `no_std` aj `alloc`.

## Ukážka použitia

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

  // Odhad jednobitovej binárnej kvantizácie založený na ortogonálnej rotácii bez matíc.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Popis rozhraní

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funkcie na výpočet vzdialeností medzi rezbami vektorov
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: bezkopírovacie funkcie na výpočet vzdialeností z pôvodných little-endianových byte rezbami
- `fwht_in_place`: normalizovaná rýchla Walshovova–Adamarova transformácia priamo na mieste
- `BinaryQuantizer` a `BinaryCode`: rozhrania na jednobitové kvantizačné kódovanie a odhad
- `Error`: výčet chýb pre nesúladné rozmiery, neplatnú dĺžku bajtov a prázdny vektor
