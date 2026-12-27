# vec_dist

Vektoralapú kereséshez és adatbázisbeli távolságszámításhoz készült, platformfüggetlen vektorizált operátor-könyvtár, tisztán biztonságos Rust megvalósítással, `no_std` támogatással. A [fearless_simd](https://crates.io/crates/fearless_simd) segítségével gyorsítja a lebegőpontos és a nullaköltségű little-endian bájtszelet-távolságmagfüggvényeket, továbbá mátrix nélküli gyors Walsh–Adama-transzformációt és egybites bináris kvantálási becslőt is kínál.

## Jellemzők

- Távolságmagfüggvények: lefedik a Manhattan-távolságot, a négyzetes euklidészi távolságot, az euklidészi távolságot, a belső szorzatot, a koszinusz-távolságot és a második normát; emellett elérhetők a little-endian bájtszeleteket közvetlenül olvasó, nullaköltségű változatok is
- Mátrix nélküli ortogonális forgatás: a `fwht_in_place` vektorizált pillangóműveletekkel helyben végzi el a normalizált gyors Walsh–Adama-transzformációt
- Egybites bináris kvantálás: a `BinaryQuantizer` és a `BinaryCode` determinisztikus előjelcserével és ortogonális forgatással sűríti a nagy dimenziószámú vektorokat, torzítatlan becslést adva a belső szorzathoz és a négyzetes euklidészi távolsághoz
- Null `unsafe` megvalósítás, `no_std` és `alloc` támogatással

## Használati példa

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

  // Mátrix nélküli ortogonális forgatáson alapuló egybites bináris kvantálási becslés.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## API ismertető

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: szeletelt vektorok távolságát számító függvények
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: little-endian nyers bájtszeletekről működő, nullaköltségű távolságfüggvények
- `fwht_in_place`: helyben végrehajtott, normalizált gyors Walsh–Adama-transzformáció
- `BinaryQuantizer` és `BinaryCode`: egybites kvantálási kódolási és becslési felületek
- `Error`: dimenzió-összeegyeztethetlenségi, érvénytelen bájthosszúságú és üres vektorra vonatkozó hibaenum
