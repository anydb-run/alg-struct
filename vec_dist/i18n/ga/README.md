# vec_dist

Leabharlann thras-ardán d'oibreoirí veicteoraighiúilte do chuardach veicteoraigh agus ríomh fad i mbunachair sonraí, curtha i gcrích i Rust glan sábháilte agus ag tacú le `no_std`. Trí [fearless_simd](https://crates.io/crates/fearless_simd) déantar núicléasacha fad snámhphointe agus sleamhnán bhaití beag-end gan chóipeáil a luathú, agus soláthraítear claochlú tapa Walsh-Hadamard gan maitrís agus meastóir dháthach aon bhite.

## Gnéithe

- Núicléasacha fad: clúdaíonn siad fad Manhattan, fad Eocladaigh cearnaithe, fad Eocladaigh, táirge inmheánach, fad cosainéise agus norm Eocladaigh; soláthraítear leagananna gan chóipeáil freisin a léann sleamhnáin bhaití beag-end go díreach
- Imrothlú ortagánach gan maitrís: úsáideann `fwht_in_place` oibríochtaí sionbail veicteoraighiúilte chun an chlaochlú tapa Walsh-Hadamard normalaithe a chur i gcrích in suíomh
- Dáthachtú aon bhite: trí `BinaryQuantizer` agus `BinaryCode` a chomhcheangal, déantar suaitheadh comharthaí suaimhneach agus imrothlú ortagánach a úsáid chun veicteoirí ardtoiseach a chomhbhrú, agus soláthraítear meastacháin éalaithe ar an táirge inmheánach agus ar fhad Eocladaigh cearnaithe
- Cur chun feidhme gan `unsafe` ar chor ar bith, ag tacú le `no_std` agus `alloc`

## Léirithe úsáide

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

  // Meastóireacht dháthach aon bhite bunaithe ar imrothlú ortagánach gan maitrís.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Sonraíocht comhéadain

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: feidhmeanna fad do vheicteoirí sleamhnán
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: feidhmeanna fad gan chóipeáil do shleamhnáin bhaití bunaidh beag-end
- `fwht_in_place`: claochlú tapa Walsh-Hadamard normalaithe in suíomh
- `BinaryQuantizer` agus `BinaryCode`: comhéadain chódú agus meastóireachta don dáthachtú aon bhite
- `Error`: eintéis earráidí do neamhréamhaíocht toise, fad baití neamhbhailí agus veicteoirí folmha
