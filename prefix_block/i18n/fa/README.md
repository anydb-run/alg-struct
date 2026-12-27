# prefix_block

کتابخانهٔ رمزگذاری/رمزگشاییِ بلوک‌های ترتیبیِ مبتنی بر پیشوندِ افزایشیِ نقاط راه‌اندازی مجددِ قطعی، با پشتیبانی از `no_std` و نمایِ امانتیِ بدون کپی.

از [eliasfano](https://crates.io/crates/eliasfano) برای نمایه‌سازی فشردهٔ جابه‌جایی بایتیِ نقاط راه‌اندازی مجدد و از [fearless_simd](https://crates.io/crates/fearless_simd) برای محاسبهٔ برداریِ طول پیشوند مشترک کلیدهای مجاور استفاده می‌کند؛ مناسب برای بلوک‌های دادهٔ SST و بلوک‌های متادیتای فشردهٔ اشیاء.

${ ./bench.md }

## ویژگی‌ها

- نوشتن کلیدها به‌ترتیبِ افزایشیِ بایتی الزامی است و کلیدهای تکراری یا خارج از ترتیب رد می‌شوند
- کلید کامل و پسوندِ افزایشیِ پیشوند را بر اساس فاصلهٔ راه‌اندازی مجدد ذخیره می‌کند و با ترکیب کدگذاری اعداد صحیحِ متغیرطول، هزینهٔ پیشوندهای تکراری را کاهش می‌دهد
- از کدگذاری ایلز-فانو برای جابه‌جایی بایتیِ نقاط راه‌اندازی مجدد استفاده می‌کند و بخشِ رمزگشا با استفاده از نمایِ بدون کپی، موقعیت را با جست‌وجوی دودویی تعیین می‌کند
- در انتهای داده، عدد جادویی، نسخه، پرچم‌های ذخیره‌شده و اعتبارسنجیِ طول وجود دارد؛ ورودی‌های قطع‌شده، آسیب‌دیده یا دارای چیدمان نامعتبر را بدون ایجاد خرابی، با بازگرداندن خطا پردازش می‌کند
- `get` بدون تخصیص حافظهٔ پشته، جست‌وجو می‌کند و یک برشِ امانتیِ مقدار را برمی‌گرداند؛ همچنین با فراهم‌کردن یک نشانگر دوطرفه، پیمایشِ ترتیبی و معکوس را پشتیبانی می‌کند
- پیاده‌سازیِ کاملاً امنِ Rust، بدون هیچ `unsafe`

## نمونهٔ استفاده

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // کلیدهای اشیاءِ چندمستأجری را که به‌ترتیبِ افزایشیِ بایتی نوشته می‌شوند، ثبت کنید.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // اعتبارسنجیِ بدون کپی و اجرای جست‌وجوی نقطه‌ای.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // موقعیتِ اولین کلیدِ بزرگتر یا مساویِ هدف را پیدا کنید و به‌سمت جلو پیمایش کنید.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## توضیحات رابط

- `DEFAULT_RESTART_INTERVAL`: ثابتِ پیش‌فرضِ فاصلهٔ نقاط راه‌اندازی مجدد
- `BlockBuilder`: سازندهٔ بلوک که `new`، `with_restart_interval`، `push`، `len`، `is_empty`، `finish` و `finish_into` را فراهم می‌کند
- `BlockRef`: نمایِ فقط‌خواندنیِ بدون کپیِ مبتنی بر بایت‌های سریال‌شده که `from_bytes`، `len`، `is_empty`، `restart_interval`، `get`، `seek` و `iter` را فراهم می‌کند
- `Cursor`: نشانگرِ دوطرفه که `valid`، `key`، `val`، `advance`، `prev`، `seek_to_first` و `seek_to_last` را فراهم می‌کند
- `common_prefix_len`: با استفاده از دستورات برداری، طول بیشینهٔ پیشوند مشترک دو برشِ بایتی را محاسبه می‌کند
- `Error`: فهرستِ خطاها که هنگام شکست در ساخت یا اعتبارسنجی بازگردانده می‌شود و `Display` و `core::error::Error` را پیاده‌سازی می‌کند
