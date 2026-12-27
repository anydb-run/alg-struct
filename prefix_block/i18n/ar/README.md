# prefix_block

مكتبة ترميز وفك ترميز كتل مرتبة بمسار زيادة بادئات مع نقاط إعادة تشغيل حتمية، تدعم `no_std` وعروض الاستعارة بدون نسخ.

تستخدم [eliasfano](https://crates.io/crates/eliasfano) لفهرسة إزاحات بايت نقاط إعادة التشغيل بشكل مدمج، وتستخدم [fearless_simd](https://crates.io/crates/fearless_simd) لحساب طول البادئة المشتركة بين المفاتيح المتجاورة بتوجيه متجهي، ومناسبة لكتل بيانات SST وكتل البيانات الوصفية المدمجة للكائنات.

${ ./bench.md }

## الميزات

- تتطلب بصرامة أن تُكتب المفاتيح بترتيب متزايد حسب البايتات، وترفض المفاتيح المكررة أو غير المرتبة
- تخزن المفاتيح الكاملة واللاحقات المتزايدة على البادئة وفقًا لفاصل إعادة التشغيل، مع ترميز أعداد صحيحة متغيرة الطول لتقليل تكلفة البادئات المكررة
- تستخدم ترميز Elias-Fano لإزاحات بايت نقاط إعادة التشغيل، ويقوم طرف فك الترميز بالتحديد بالانقسام الثنائي عبر عرض استعارة بدون نسخ
- ينتهي بترميز سحري وإصدار وعلامات محجوزة وتحقق من الطول، ويُرجع خطأً عند إدخال مبتور أو تالف أو ذي تخطيط غير صالح دون حدوث انهيار
- يبحث `get` دون تخصيص ذاكرة مستودع ويُرجع شريحة قيمة مستعارة، ويوفر مؤشرًا ثنائي الاتجاه يدعم التمرير المتسلسل والعكسي
- تطبيق Rust آمن بالكامل، بدون أي `unsafe`

## مثال على الاستخدام

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // كتابة مفاتيح كائنات متعددة المستأجرين بترتيب متزايد صارم حسب البايتات.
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

  // التحقق من الصحة بدون نسخ وتنفيذ بحث نقطي.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // تحديد أول مفتاح أكبر من أو يساوي الهدف والتمرير بعده.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## وصف الواجهات

- `DEFAULT_RESTART_INTERVAL`: ثابت فاصل إعادة التشغيل الافتراضي
- `BlockBuilder`: باني الكتل، يوفر `new` و`with_restart_interval` و`push` و`len` و`is_empty` و`finish` و`finish_into`
- `BlockRef`: عرض للقراءة فقط بدون نسخ يعتمد على البايتات المسلسلة، يوفر `from_bytes` و`len` و`is_empty` و`restart_interval` و`get` و`seek` و`iter`
- `Cursor`: مؤشر ثنائي الاتجاه، يوفر `valid` و`key` و`val` و`advance` و`prev` و`seek_to_first` و`seek_to_last`
- `common_prefix_len`: يحسب أطول بادئة مشتركة بين شريحتي بايت باستخدام تعليمات متجهات
- `Error`: تعداد أخطاء يُرجع عند فشل البناء أو التحقق، ويُنفذ `Display` و`core::error::Error`
