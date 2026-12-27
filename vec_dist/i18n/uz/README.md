# vec_dist

Vektorli qidiruv va maʼlumotlar bazasidagi masofa hisoblashlari uchun moʻljallangan platformalararo vektorlashtirilgan operatorlar kutubxonasi; toʻliq xavfsiz Rust tilida amalga oshirilgan va `no_std`ni qoʻllab-quvvatlaydi. [fearless_simd](https://crates.io/crates/fearless_simd) yordamida suzuvchi nuqtali sonlar hamda nol nusxalashli little-endian bayt kesimlari orasidagi masofa yadro funksiyalari tezlashtiriladi, shuningdek, matritsasiz tezkor Uolsh–Adama almashtirishi va bir bitli ikkilik kvantlash baholagichi taqdim etiladi.

## Xususiyatlar

- Masofa yadro funksiyalari: Manhattan masofasi, kvadrat Yevklid masofasi, Yevklid masofasi, ichki koʻpaytma, kosinus masofasi va ikkinchi normani qamrab oladi; shuningdek, little-endian bayt kesimlarini bevosita oʻqiydigan nol nusxalashli versiyalar ham mavjud
- Matritsasiz ortogonal burilish: `fwht_in_place` vektorlashtirilgan kapalak operatsiyalari yordamida normallashtirilgan tezkor Uolsh–Adama almashtirishini joyida bajaradi
- Bir bitli ikkilik kvantlash: `BinaryQuantizer` va `BinaryCode` aniqlangan belgi almashtirishini ortogonal burilish bilan uygʻunlashtirib yuqori oʻlchamli vektorlarni siqadi va ichki koʻpaytma hamda kvadrat Yevklid masofasining beparvoz baholarini taqdim etadi
- Nol `unsafe` operatsiyasi; `no_std` va `alloc`ni qoʻllab-quvvatlaydi

## Ishlatish namoyishi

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

  // Matritsasiz ortogonal burilishga asoslangan bir bitli ikkilik kvantlash baholashi.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Interfeyslar tavsifi

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: kesim vektorlari orasidagi masofani hisoblovchi funksiyalar
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: little-endian asl bayt kesimlaridan foydalanadigan nol nusxalashli masofa funksiyalari
- `fwht_in_place`: joyida normallashtirilgan tezkor Uolsh–Adama almashtirishi
- `BinaryQuantizer` va `BinaryCode`: bir bitli kvantlash kodlashi va baholash interfeyslari
- `Error`: oʻlchamlarning mos kelmasligi, bayt uzunligining nojoʻra boʻlishi va boʻsh vektor xatolari uchun enumeratsiya
