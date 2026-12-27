# vec_dist

Multiplatformní knihovna vektorizačních operátorů pro vektorové vyhledávání a výpočty vzdáleností v databázích; čistá implementace v bezpečném Rustu s podporou `no_std`. Zrychluje jádrové funkce pro výpočet vzdáleností s pohyblivou řádovou čárkou i zero-copy malými endianními byteovými řezy pomocí [fearless_simd](https://crates.io/crates/fearless_simd), a nabízí bezmaticovou rychlou Walshovu–Adamardovu transformaci i odhadovač pro jednobitovou binární kvantizaci.

## Funkce

- Jádrové funkce vzdálenosti: pokrývají Manhattanovu vzdálenost, kvadrát eukleidovské vzdálenosti, eukleidovskou vzdálenost, skalární součin, kosinovou vzdálenost a druhou normu; zároveň poskytují zero-copy verze pro přímé načtení malých endianních byteových řezů
- Bezmaticová ortogonální rotace: `fwht_in_place` pomocí vektorizovaných motýlkových operací provádí normalizovanou rychlou Walshovu–Adamardovu transformaci přímo na místě
- Jednobitová binární kvantizace: `BinaryQuantizer` a `BinaryCode` kombinují deterministické obracení znaménka s ortogonální rotací pro kompresi vysokorozměrných vektorů a poskytují nestranné odhady skalárního součinu a kvadrátu eukleidovské vzdálenosti
- Implementace bez jediného `unsafe`, s podporou `no_std` i `alloc`

## Ukázka použití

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

  // Odhad na základě jednobitové binární kvantizace s bezmaticovou ortogonální rotací.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Popis rozhraní

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funkce pro výpočet vzdálenosti vektorových řezů
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: zero-copy funkce pro výpočet vzdálenosti z původních malých endianních byteových řezů
- `fwht_in_place`: normalizovaná rychlá Walshova–Adamardova transformace prováděná přímo na místě
- `BinaryQuantizer` a `BinaryCode`: rozhraní pro jednobitové kvantizační kódování a odhad
- `Error`: výčet chyb pro nesoulad rozměrů, neplatnou délku bajtů a prázdný vektor
