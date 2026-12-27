# eliasfano

کتابخانهٔ فشردهٔ رمزگذاری و رمزگشایی الیاس-فانو برای دنباله‌های یکنواخت و غیرکاهندهٔ `u64`، با پشتیبانی از `no_std` و نمای امانتی بدون کپی، که از [fearless_simd](https://crates.io/crates/fearless_simd) برای شتاب‌دهی به جداسازی و بازگردانی دسته‌ای بیت‌های پایین و بالا استفاده می‌کند.

مناسب برای سناریوهای حساس به فضای ذخیره‌سازی شامل دنباله‌های صحیح منظم مانند فهرست جابه‌جایی بلوک‌های SST و فهرست‌های معکوس.

${ ./bench.md }

## ویژگی‌ها

- ترکیب آرایهٔ فشردهٔ بیتیِ بیت‌های پایین با نقشهٔ بیتیِ کُدگذاری یکنواختِ بیت‌های بالا؛ فضای مصرف‌شده به حد پایین نظری اطلاعات نزدیک است.
- نمایه‌سازی `select1` با نمونه‌برداری دوره‌ای، برای پشتیبانی از دسترسی تصادفی در زمان ثابت و جست‌وجوی سریع دنبال‌هاله.
- فرمت سریال‌سازی شامل عدد جادویی و اعتبارسنجی نسخه است؛ مرحلهٔ رمزگشایی طول، بیت‌های پرکننده، نمایه‌های نمونه‌برداری، مرزهای سرریز و یکنواختی را به‌دقت بررسی می‌کند.
- امکان امانت‌گیری مستقیم بایت‌های سریال‌شده با `EliasFanoRef`، بدون تخصیص حافظهٔ اضافی یا الزامات ترازبندی.
- پیاده‌سازی کاملاً امن در Rust، بدون هیچ `unsafe`.

## نمونه استفاده

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ساخت دنبالهٔ جابه‌جایی یکنواخت و غیرکاهنده، مانند موقعیت بلوک‌های SST یا فهرست‌های معکوس.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // دسترسی تصادفی و جست‌وجوی دنبال‌هاله.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // دسترسی تصادفی دسته‌ای.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ساخت نمای بدون کپی مستقیماً از بایت‌های سریال‌شده.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## توضیحات رابط

- `EliasFano`: ساختار رمزگذاری و رمزگشاییِ دارای ذخیره‌سازی پایه، که `from_sorted`، `from_bytes`، `to_bytes`، `encode_to`، `as_ref`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty`، `max_val`، `bytes` و `bits_per_entry` را فراهم می‌کند.
- `EliasFanoRef`: نمای فقط‌خواندنیِ بدون کپی مبتنی بر بایت‌های سریال‌شده یا `EliasFano`، که `from_bytes`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty` و `max_val` را فراهم می‌کند.
- `Iter`: تکرارگر برای پیمایش ترتیبی تمام مقادیر، که `Iterator` و `ExactSizeIterator` را پیاده‌سازی می‌کند.
- `Error`: تعداد خطاها که در صورت شکست رمزگذاری یا اعتبارسنجی بازگردانده می‌شود و `Display` و `core::error::Error` را پیاده‌سازی می‌کند.
