# vec_dist

Krossplattforsbókasafn vektorreikna fyrir vektorleit og fjarlægðarreikning í gagnagrunnum, hreint öruggt Rust-útfærsla sem styður `no_std`. Með [fearless_simd](https://crates.io/crates/fearless_simd) eru fljótlegir kjarnar fyrir fjarlægðir á flotatölum og án afritunar á lítla-endi-baítaskerðum, auk fljótlegs Walsh-Adamar-umskiptis án fylkja og metna fyrir einn-bita tvíundarmælingu.

## Eiginleikar

- Fjarlægðarkjarnar: Þau ná yfir Manhattan-fjarlægð, ferkantaða Evklíðsfjarlægð, Evklíðsfjarlægð, innfeldi, kósínusfjarlægð og tvíundarnorm, auk útgáfu án afritunar sem les lítla-endi-baítaskerð beint
- Ortógonal snúningur án fylkja: `fwht_in_place` notar vektoríska flöguvinnslu til að framkvæma staðlað fljótlegt Walsh-Adamar-umskipti á staðnum
- Einn-bita tvíundarmæling: `BinaryQuantizer` og `BinaryCode` sameina ákveðin tekenhvörf og ortógonal snúning til að þjappa hávíddar vektorum og veita óhlutbundna mat á innfeldi og ferkantaða Evklíðsfjarlægð
- Útfærsla án `unsafe`, með stuðningi fyrir `no_std` ásamt `alloc`

## Notkunardæmi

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

  // Mat á einn-bita tvíundarmælingu byggð á ortógonalri snúningi án fylkja.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Skýring á viðmótum

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: Fjarlægðarföll fyrir skeraðar vektorar
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: Fjarlægðarföll án afritunar fyrir lítla-endi-baítaskerð
- `fwht_in_place`: Staðlað fljótlegt Walsh-Adamar-umskipti á staðnum
- `BinaryQuantizer` og `BinaryCode`: Viðmót fyrir einn-bita mælingu, kóðun og mat
- `Error`: Villulisti fyrir ósamræmanlegar víddir, ógilda baítalengd og tóm vektor
