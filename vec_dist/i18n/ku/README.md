# vec_dist

Pirtûkxaneya operatorên vektorîzekirî ya pir-platformî ji bo lêgerîna vektorî û hesabkirina dûrahiyên bingeha daneyan, bi Rusta paqij û ewle pêk hatiye û piştgirî dide `no_std`. Bi alîkariya [fearless_simd](https://crates.io/crates/fearless_simd) fonksiyonên bingehîn ên dûrahiyê ji bo hejmarên xal-veqetandî û parçeyên byte-yên endiyan ên bê-koopîkirin bilez dike, û veguherîna Walsh-Adama ya bilez bê-matrîs û texmînkerê vegerandina duqîmetî ya yek-bitî pêşkêş dike.

## Taybetmendî

- Fonksiyonên bingehîn ên dûrahiyê: dûrahiya Manhattanê, dûrahiya Euklîdî ya çargoşe, dûrahiya Euklîdî, berheva hundirîn, dûrahiya kosînusê û norma duyemîn dihewîne; herwiha guhertoyên bê-koopîkirin ên ku rasterast parçeyên byte-yên endiyan dixwînin jî pêşkêş dike.
- Zivirîna ortogonal bê-matrîs: `fwht_in_place` bi operasyonên keleşêrî yên vektorîzekirî veguherîna Walsh-Adama ya bilez û normalîzekirî li cihê xwe pêk tîne.
- Vegerandina duqîmetî ya yek-bitî: `BinaryQuantizer` û `BinaryCode` bi tevlihevkirina guhertina nîşanê ya diyarker û zivirîna ortogonal vektorên pîvanbilind kompres dikin û ji bo berheva hundirîn û dûrahiya Euklîdî ya çargoşe texmînên bêalî pêşkêş dikin.
- Pêkanîna bi `unsafe`-ya sifir, piştgirî dide `no_std` bi `alloc`.

## Nîşandana bikaranînê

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

  // Texmîna vegerandina duqîmetî ya yek-bitî li ser bingeha zivirîna ortogonal bê-matrîs.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Şîroveya navgînên API-yê

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`: fonksiyonên dûrahiyê ji bo vektorên parçe
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`: fonksiyonên dûrahiyê yên bê-koopîkirin ji bo parçeyên byte-yên orîjînal ên endiyan
- `fwht_in_place`: veguherîna Walsh-Adama ya bilez û normalîzekirî li cihê xwe
- `BinaryQuantizer` û `BinaryCode`: navgînên API-yê ji bo kodkirin û texmîna vegerandina yek-bitî
- `Error`: enûmerasyona xeletiyên wekî pîvanên ku li hev nayên, dirêjahiya byte-yên neqanûnî û vektorên vala
