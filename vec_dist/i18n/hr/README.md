# vec_dist

Višerazinska biblioteka vektorskih operatora za vektorsko pretraživanje i izračunavanje udaljenosti u bazama podataka, potpuno sigurno implementirana u Rustu s podrškom za `no_std`. Koristeći [fearless_simd](https://crates.io/crates/fearless_simd), ubrzava jezgrene funkcije za udaljenost s pomičnim zarezom i bez kopiranja endijanskih bajtnih presjeka te nudi brzu Walsh-Adamardovu transformaciju bez matrica i procjenjivač za jednobitnu binarnu kvantizaciju.

## Značajke

- Jezgrene funkcije za udaljenost: obuhvaćaju Manhattanovu udaljenost, kvadrat euklidske udaljenosti, euklidsku udaljenost, skalarni produkt, kosinusnu udaljenost i euklidsku normu, uz verzije bez kopiranja koje izravno čitaju endijanske bajtne presjeke
- Ortogonalna rotacija bez matrica: `fwht_in_place` pomoću vektoriziranih leptirastih operacija na licu mjesta provodi normaliziranu brzu Walsh-Adamardovu transformaciju
- Jednobitna binarna kvantizacija: `BinaryQuantizer` i `BinaryCode` kombiniraju determinističko preokretanje predznaka s ortogonalnom rotacijom radi kompresije visokodimenzionalnih vektora, pružajući nepristrane procjene skalarnog produkta i kvadrata euklidske udaljenosti
- Implementacija bez `unsafe` koda, s podrškom za `no_std` uz `alloc`

## Primjer uporabe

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

  // Procjena jednobitne binarne kvantizacije zasnovana na ortogonalnoj rotaciji bez matrica.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Opis sučelja

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funkcije za udaljenost vektora u obliku presjeka
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funkcije za udaljenost bez kopiranja iz sirovih endijanskih bajtnih presjeka
- `fwht_in_place`: normalizirana brza Walsh-Adamardova transformacija na licu mjesta
- `BinaryQuantizer` i `BinaryCode`: sučelja za jednobitno kvantizacijsko kodiranje i procjenu
- `Error`: enumeracija pogrešaka: neusklađene dimenzije, nevaljana duljina bajtova i prazan vektor
