# ptr_mph

کتابخانهٔ هشینگ کامل مینیمال PtrHash برای مجموعه‌های کلید منحصربه‌فرد و ثابت، با پشتیبانی از `no_std` و نمای امانتی بدون کپی؛ از [eliasfano](https://crates.io/crates/eliasfano) برای فشرده‌سازی و بازنگاشت سرریز، از [ihash](https://crates.io/crates/ihash) برای هشینگ کلیدهای بایتی و از [fearless_simd](https://crates.io/crates/fearless_simd) برای شتاب‌بخشی به ترکیب هشینگ دسته‌ای و محاسبهٔ مقادیر هدایت‌کننده استفاده می‌کند.

مناسب برای سناریوهایی مانند نمایهٔ لغت‌نامه، جدول مسیریابی ثابت و اسنپ‌شات کلید-مقدارِ فقط‌خواندنی که به مصرف حافظهٔ اندک و دسترسی با زمان ثابت نیاز دارند.

${ ./bench.md }

## ویژگی‌ها

- از مقادیر هدایت‌کننده با عرض ثابت و استراتژی سطل‌بندی مایل 60/30 استفاده می‌کند؛ سطل‌های بزرگ در اولویت قرار می‌گیرند و با مکان‌یابی کاکویی محدود همراه‌اند
- جایگاه‌های سرریز با استفاده از [eliasfano](https://crates.io/crates/eliasfano) به‌صورت یک دنبالهٔ غیرکاهشی یکنواخت کدگذاری می‌شوند و پرسش امانتی بدون کپی را فراهم می‌کنند
- در مرحلهٔ ساخت، تکرارهای هشینگ را تشخیص داده و ورودی را رد می‌کند تا از تعارض‌های خاموش جلوگیری شود
- قالب سریال‌سازی شامل عدد جادویی و اعتبارسنجی نسخه است؛ مرحلهٔ رمزگشایی فیلدهای سرآیند، مرزهای طول و دامنهٔ مقادیر بازنگاشت را به‌دقت بررسی می‌کند
- `PtrMphRef` امکان امانت‌گیری مستقیم از بایت‌های سریال‌شده را فراهم می‌کند، بدون نیاز به تخصیص حافظهٔ اضافی یا الزامات ترازبندی
- پیاده‌سازی کاملاً امن در Rust، بدون هیچ `unsafe`

## نمونهٔ استفاده

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ساخت جدول هشینگ کامل مینیمال بر پایهٔ مجموعهٔ کلیدهای رشته‌ای ثابت.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // بررسی اینکه هر کلید به‌طور یکتا به جایگاهی در بازهٔ 0..len نگاشت می‌شود.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // استفاده از SIMD برای پرسش دسته‌ای از نمایه.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ساخت نمای بدون کپی مستقیماً از بایت‌های سریال‌شده.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## توضیحات رابط

- `PtrMph`: جدول هشینگ کامل مینیمالِ مالک حافظهٔ پایینی که متدهای `from_hashes`، `from_keys`، `index_hash`، `index_key`، `index_batch`، `len`، `is_empty`، `bytes`، `bits_per_key`، `to_bytes`، `from_bytes` و `as_ref` را ارائه می‌دهد
- `PtrMphRef`: نمای فقط‌خواندنی و بدون کپی بر پایهٔ بایت‌های سریال‌شده یا `PtrMph` که متدهای `from_bytes`، `index_hash`، `index_key`، `index_batch`، `len` و `is_empty` را ارائه می‌دهد
- `Error`: تعداد خطا که هنگام شکست در ساخت یا رمزگشایی برگردانده می‌شود و `Display` و `core::error::Error` را پیاده‌سازی می‌کند
