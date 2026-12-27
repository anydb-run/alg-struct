# vec_dist

Vektor axtarışı və verilənlər bazalarında məsafə hesablamaları üçün platformalararası vektorlaşdırma operatorları kitabxanası; tamamilə təhlükəsiz Rust reallaşdırmasıdır və `no_std` dəstəkləyir. [fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə nöqtəli komalı ədədlər və sıfır köçürməli little-endian bayt dilimləri üçün məsafə nüvə funksiyaları sürətləndirilir, həmçinin matrisiz sürətli Volş–Adamar çevirməsi və birbitli ikili kvantlaşdırma qiymətləndiricisi təqdim olunur.

## Xüsusiyyətlər

- Məsafə nüvə funksiyaları: Manhetten məsafəsi, kvadrat Yevklid məsafəsi, Yevklid məsafəsi, daxili hasil, kosinus məsafəsi və ikinci normanı əhatə edir, həmçinin little-endian bayt dilimlərini birbaşa oxuyan sıfır köçürməli versiya təqdim olunur
- Matrisiz ortoqonal çevirmə: `fwht_in_place` vektorlaşdırılmış kəpənək əməliyyatlarından istifadə edərək normallaşdırılmış sürətli Volş–Adamar çevirməsini yerində həyata keçirir
- Birbitli ikili kvantlaşdırma: `BinaryQuantizer` və `BinaryCode` deterministik işarə çevirməsi ilə ortoqonal çevirməni birləşdirərək yüksəkölçülü vektorları sıxır, daxili hasil və kvadrat Yevklid məsafəsi üçün qərəzsiz qiymətləndirmə təklif edir
- Sıfır `unsafe` reallaşdırması, `no_std` və `alloc` dəstəyi

## İstifadə nümunəsi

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

  // Matrisiz ortoqonal çevirməyə əsaslanan birbitli ikili kvantlaşdırma qiymətləndirməsi.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Arayüz izahı

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: dilim vektorlarının məsafə funksiyaları
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: little-endian xam bayt dilimləri üçün sıfır köçürməli məsafə funksiyaları
- `fwht_in_place`: yerində normallaşdırılmış sürətli Volş–Adamar çevirməsi
- `BinaryQuantizer` və `BinaryCode`: birbitli kvantlaşdırma kodlaşdırma və qiymətləndirmə arayüzləri
- `Error`: ölçü uyğunsuzluğu, qeyri-keçərli bayt uzunluğu və boş vektor xətası enumu
