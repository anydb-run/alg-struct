# vec_dist

Vektör aramaları ve veritabanı mesafe hesaplamaları için platformlar arası vektörleştirme operatör kütüphanesi; tamamen güvenli Rust ile uygulanmış olup `no_std` desteği sunar. [fearless_simd](https://crates.io/crates/fearless_simd) aracılığıyla kayan nokta ve sıfır kopyalamalı little-endian bayt dilimi mesafe çekirdek fonksiyonlarını hızlandırır; matris gerektirmeyen hızlı Walsh-Hadamard dönüşümü ile tek bitlik ikili nicemleme tahmincisi sağlar.

## Özellikler

- Mesafe çekirdek fonksiyonları: Manhattan mesafesi, karesel Öklid mesafesi, Öklid mesafesi, iç çarpım, kosinüs mesafesi ve L2 normunu kapsar; aynı zamanda little-endian bayt dilimlerini doğrudan okuyan sıfır kopyalamalı sürümler de sunar
- Matris gerektirmeyen ortogonal rotasyon: `fwht_in_place`, vektörleştirilmiş kelebek işlemleriyle normalleştirilmiş hızlı Walsh-Hadamard dönüşümünü yerinde gerçekleştirir
- Tek bitlik ikili nicemleme: `BinaryQuantizer` ve `BinaryCode`, belirlenimsel işaret tersine çevirme ile ortogonal rotasyonu birleştirerek yüksek boyutlu vektörleri sıkıştırır; iç çarpım ve karesel Öklid mesafesi için yansız tahminler sunar
- Sıfır `unsafe` kullanımıyla uygulanmış olup `no_std` artı `alloc` desteği sunar

## Kullanım Örneği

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

  // Matris gerektirmeyen ortogonal rotasyona dayalı tek bitlik ikili nicemleme tahmini.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Arayüz Açıklamaları

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: Dilim tabanlı vektör mesafe fonksiyonları
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: Little-endian ham bayt dilimlerinden sıfır kopyalamalı mesafe fonksiyonları
- `fwht_in_place`: Yerinde normalleştirilmiş hızlı Walsh-Hadamard dönüşümü
- `BinaryQuantizer` ve `BinaryCode`: Tek bitlik nicemleme kodlama ve tahmin arayüzleri
- `Error`: Boyut uyuşmazlığı, geçersiz bayt uzunluğu ve boş vektör hatalarını temsil eden enum
