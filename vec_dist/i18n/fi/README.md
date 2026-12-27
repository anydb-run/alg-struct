# vec_dist

Alustariippumaton vektorointioperaattorikirjasto vektorihakuun ja tietokantojen etäisyyslaskentaan, toteutettu puhtaasti turvallisella Rust-kielellä ja tukee `no_std`-ympäristöä. [fearless_simd](https://crates.io/crates/fearless_simd) -kirjaston avulla nopeutetaan liukuluku- ja nollakopiointipohjaisten little-endian-baittisiivujen etäisyysytinfunktioiden suorituskykyä sekä tarjotaan matriisiton nopea Walsh–Hadamard-muunnos ja yhden bitin binäärikvantittauksen estimaattori.

## Ominaisuudet

- Etäisyysytinfunktiot: kattavat Manhattan-etäisyyden, neliöllisen euklidisen etäisyyden, euklidisen etäisyyden, pistetulon, kosinusetäisyyden ja L2-normin sekä tarjoavat nollakopiointiversiot, jotka lukevat little-endian-baittisiivuja suoraan
- Matriisiton ortogonaalinen rotaatio: `fwht_in_place` suorittaa normalisoidun nopean Walsh–Hadamard-muunnoksen paikan päällä vektoroiduilla perhoshäntäoperaatioilla
- Yhden bitin binäärikvanttaus: `BinaryQuantizer` ja `BinaryCode` yhdistävät deterministisen merkkien kääntämisen ja ortogonaalisen rotaation korkeadimensionaalisten vektorien pakkaukseen sekä tarjoavat pistetulon ja neliöllisen euklidisen etäisyyden harhatonta estimaattia
- Nolla `unsafe`-käyttöä, tukee `no_std`-ympäristöä `alloc`-ominaisuuden kanssa

## Käyttöesimerkki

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

  // Matriisittomaan ortogonaaliseen rotaatioon perustuva yhden bitin binäärikvantittauksen estimaatti.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Rajapintaselostus

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: siivuvetoreiden etäisyysfunktiot
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: little-endian-baittisiivujen nollakopiointiset etäisyysfunktiot
- `fwht_in_place`: normalisoitu nopea Walsh–Hadamard-muunnos paikan päällä
- `BinaryQuantizer` ja `BinaryCode`: yhden bitin kvantittauksen koodaus- ja estimaattorirajapinnat
- `Error`: mittaepäyhtenevyyden, pätemättömän baittipituuden ja tyhjän vektorin virheenumeraatio
