# vec_dist

کتابخانه‌ای چندسکویی برای عملگرهای برداری، ویژهٔ بازیابی برداری و محاسبهٔ فاصله در پایگاه‌داده‌ها؛ پیاده‌سازی کاملاً امن به زبان Rust و سازگار با `no_std`. با بهره‌گیری از [fearless_simd](https://crates.io/crates/fearless_simd)، هسته‌های محاسبهٔ فاصله روی اعداد ممیز شناور و برش‌های بایتی little-endian بدون کپی‌کردن شتاب می‌یابند؛ همچنین تبدیل سریع والاش–آدامار بدون ماتریس و برآوردگر کم‌بیت‌سازی دوتایی یک‌بیتی ارائه می‌شود.

## ویژگی‌ها

- هسته‌های محاسبهٔ فاصله: فاصلهٔ منهتن، فاصلهٔ اقلیدسی مربعی، فاصلهٔ اقلیدسی، حاصل‌ضرب داخلی، فاصلهٔ کسینوسی و نرم اقلیدسی را پوشش می‌دهند؛ نسخه‌های بدون کپی‌کردن برای خواندن مستقیم برش‌های بایتی little-endian نیز در دسترس‌اند
- چرخش متعامد بدون ماتریس: `fwht_in_place` با استفاده از عملیات پروانه‌ای برداری، تبدیل سریع والاش–آدامار نرمال‌شده را در‌جا انجام می‌دهد
- کم‌بیت‌سازی دوتایی یک‌بیتی: `BinaryQuantizer` و `BinaryCode` با ترکیب وارونگی علامت قطعی و چرخش متعامد، بردارهای پُربُعد را فشرده می‌کنند و برآوردهای بی‌طرفانه‌ای از حاصل‌ضرب داخلی و فاصلهٔ اقلیدسی مربعی ارائه می‌دهند
- پیاده‌سازی بدون هیچ `unsafe` و سازگار با `no_std` به‌همراه `alloc`

## نمونه استفاده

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

  // برآورد کم‌بیت‌سازی دوتایی یک‌بیتی مبتنی بر چرخش متعامد بدون ماتریس.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## توضیحات رابط

- `l1_f32`، `l2_sq_f32`، `l2_f32`، `dot_f32`، `cosine_f32`، `l2_norm_f32`: توابع محاسبهٔ فاصله برای بردارهای برشی
- `l1_f32_le`، `l2_sq_f32_le`، `dot_f32_le`، `cosine_f32_le`، `l2_norm_f32_le`: توابع محاسبهٔ فاصله بدون کپی‌کردن برای برش‌های بایتی خام little-endian
- `fwht_in_place`: تبدیل سریع والاش–آدامار نرمال‌شده در‌جا
- `BinaryQuantizer` و `BinaryCode`: رابط‌های کدگذاری و برآورد کم‌بیت‌سازی یک‌بیتی
- `Error`: فهرست خطاهای نامطابقت ابعاد، طول غیرمعتبر بایت و بردار خالی
