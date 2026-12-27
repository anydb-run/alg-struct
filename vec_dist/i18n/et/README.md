# vec_dist

Mitmeplatvormiline vektoriseeritud operaatorite raamatukogu vektorite otsingu- ja andmebaasi kaugusearvutuseks, puhtalt ohutu Rusti implementatsioon `no_std`-i toetusega. [fearless_simd](https://crates.io/crates/fearless_simd) kiirendab ujuvkoda ning nullikopeerimise väikeselõpuliidri baasikesta kauguse tuumafunktsioone; pakub matriksita kiiret Walshi-Hadamardi transformi ja ühe-bitise binaarse kvantiseerimise hinnati.

## Omadused

- Kauguse tuumafunktsioonid: hõlmavad Manhattani kaugust, ruut-Eukleide'i kaugust, Eukleide'i kaugust, sisemise korrutise, koosinuse kaugust ja Eukleide'i normi, pakkudes samas nullikopeerimise versioone otse väikeselõpuliidri baasikesta loeks
- Matriksita ortogonaalne pööramine: `fwht_in_place` viib läbi normaliseeritud kiire Walshi-Hadamardi transformi paigal vektoriseeritud liblikadiagrammi kasutades
- Ühe-bitine binaarne kvantiseerimine: `BinaryQuantizer` ja `BinaryCode` deterministliku märkide pööramise ja ortogonaalse pööramisega komprimeerivad kõrgeima mõõtu vektoreid ning pakuvad sisemise korrutise ja ruut-Eukleide'i kauguse vigueta hinnati
- Nulli `unsafe` koodi, toetab `no_std`-i ja `alloc`-i

## Kasutusanne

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

  // Ühe-bitise binaarse kvantiseerimise vigueta hinnati matriksita ortogonaalse pööramise alusel.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Liidesekirjeldus

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: baasikesta vektori kauguse funktsioonid
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: väikeselõpuliidri baasikesta nullikopeerimise kauguse funktsioonid
- `fwht_in_place`: paigal normaliseeritud kiire Walshi-Hadamardi transform
- `BinaryQuantizer` ja `BinaryCode`: ühe-bitise kvantiseerimise kodeerimise ja hinnati liidesed
- `Error`: mõõtu mittesobivuse, ebaõige baasipikkuse ja tühja vektori veaenum
