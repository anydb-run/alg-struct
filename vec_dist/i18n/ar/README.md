# vec_dist

مكتبة عمليات تشغيلية مُتجهة متعددة المنصات موجهة لاسترجاع المتجهات وحساب المسافات في قواعد البيانات، مُنفَّذة بالكامل بلغة Rust الآمنة وتدعم `no_std`. تستفيد من [fearless_simd](https://crates.io/crates/fearless_simd) لتسريع دوال نواة المسافة المبنية على الفاصلة العائمة وشرائح البايتات ذات الترتيب الصغير دون نسخ، كما توفر تحويل والاش-أدامار السريع من دون مصفوفات ومقدِّرًا للتكميم الثنائي ببت واحد.

## الميزات

- دوال نواة المسافة: تغطي مسافة مانهاتن والمسافة الإقليدية التربيعية والمسافة الإقليدية والضرب الداخلي ومسافة جيب التمام والمعيار الثاني، مع توفير نسخ تقرأ شرائح البايتات ذات الترتيب الصغير مباشرةً دون نسخ
- الدوران المتعامد من دون مصفوفات: تُنفِّذ `fwht_in_place` تحويل والاش-أدامار السريع والمُطبَّع محليًا باستخدام عمليات فراشية مُتجهة
- التكميم الثنائي ببت واحد: يجمع `BinaryQuantizer` و`BinaryCode` بين قلب الإشارة الحتمي والدوران المتعامد لضغط المتجهات عالية الأبعاد، ويقدِّمان تقديرات غير متحيزة للضرب الداخلي والمسافة الإقليدية التربيعية
- تطبيق خالٍ من `unsafe`، ويدعم `no_std` مع `alloc`

## مثال على الاستخدام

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

  // تقدير بالتكميم الثنائي ببت واحد يعتمد على الدوران المتعامد من دون مصفوفات.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## وصف الواجهات

- `l1_f32`، `l2_sq_f32`، `l2_f32`، `dot_f32`، `cosine_f32`، `l2_norm_f32`: دوال لحساب المسافات بين شرائح المتجهات
- `l1_f32_le`، `l2_sq_f32_le`، `dot_f32_le`، `cosine_f32_le`، `l2_norm_f32_le`: دوال لحساب المسافات دون نسخ من شرائح البايتات الخام ذات الترتيب الصغير
- `fwht_in_place`: تحويل والاش-أدامار السريع والمُطبَّع محليًا
- `BinaryQuantizer` و`BinaryCode`: واجهات لتشفير وتقدير التكميم ببت واحد
- `Error`: تعداد للأخطاء الناتجة عن عدم تطابق الأبعاد أو طول البايتات غير الصالح أو المتجهات الفارغة
