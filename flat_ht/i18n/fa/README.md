# flat_ht

کتابخانه‌ای برای جدول هش تختِ برداری جهت جست‌وجو در عملگرهای اتصال هش، تجمیع هش و حذف تکرارهای پایگاه داده؛ پیاده‌سازی کاملاً امن به Rust با پشتیبانی از `no_std`. با بهره‌گیری از [fearless_simd](https://crates.io/crates/fearless_simd)، 16 بایت کنترل را یکجا به‌صورت موازی تطبیق می‌دهد و با ترکیب اثرانگشت 7 بیتی و حداکثر بارگذاری 87.5٪ تراکم برخورد کش را بهبود می‌بخشد.

## ویژگی‌ها

- گروه کنترل برداری 16 اسلاتی: `match_byte` بایت‌های کنترل را به‌صورت موازی فیلتر می‌کند و تنها با یک خواندن خط کش، بیشتر جست‌وجوهای نامعتبر را حذف می‌کند
- `FlatMultiMap`: دارای لیست پیوندی سطرهای تعبیه‌شده، بارگذاری را بر حسب اسلات‌های مختلف هش محاسبه می‌کند؛ مایل‌شدن کلیدهای تکراری گسترش بی‌معنی ظرفیت را به‌دنبال ندارد و عبور از سقف شاخص 32 بیتی خطای صریح برمی‌گرداند
- `FlatGroupTable`: برای تجمیع هش و حذف تکرارها، شماره‌های گروهی پیوسته و فشرده تخصیص می‌دهد؛ داده‌های کلید در بافرهای ستونی خارجی یا استخر حافظه می‌مانند و نیازی به کپی نیست
- پیاده‌سازی بدون هیچ `unsafe`، با پشتیبانی از `no_std` به‌همراه `alloc`

## نمونه استفاده

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // نگاشت چندمقداری سمت ساخت اتصال هش، پشتیبانی از کلیدهای تکراری و سطرهای خالی.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // جدول شماره‌های گروهی پیوسته برای تجمیع هش و حذف تکرارها.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## توضیحات رابط

- `FlatMultiMap` و `ChainIter`: جدول هشِ لیست پیوندی سطرهای چندمقداری و تکرارگر زنجیره‌ای؛ دارای `push_many`، `lookup`، `probe`، `probe_batch`، `clear`، `release`
- `FlatGroupTable`: جدول هش شماره‌های گروهی فشرده؛ دارای `find`، `find_or_insert`، `clear`
- `match_byte`: تابع تطبیق برداری گروه کنترل 16 بایتی
- `Error`: تعداد خطا برای عبور شاخص از حد مجاز
