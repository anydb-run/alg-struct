# eliasfano

مكتبة مدمجة لترميز وفك ترميز إلياس-فانو لسلاسل الأعداد `u64` غير المتناقصة، تدعم `no_std` وعروض الاستعارة عديمة النسخ، كما تسرّع عمليات تقسيم واستعادة البتات العليا والدنيا دفعةً واحدة عبر [fearless_simd](https://crates.io/crates/fearless_simd).

مناسبة لسيناريوهات سلاسل الأعداد الصحيحة المرتبة والحساسة للمساحة، مثل إزاحات كتل SST والقوائم المقلوبة.

${ ./bench.md }

## الميزات

- تخزّن مصفوفةً مدمجةً للبتات الدنيا مع خريطة بتات أحادية للبتات العليا، فتقترب مساحتها من الحد الأدنى النظري للمعلومات
- تستخدم فهرس `select1` المُعايَن بانتظام، ما يتيح القراءة العشوائية في زمن ثابت والاستعلام السريع عن العنصر التالي
- يتضمن تنسيق التسلسل رقمًا سحريًا وتحققًا من الإصدار، مع التحقق الصارم أثناء فك الترميز من الطول، وبتات الحشو، وفهارس المعاينة، وحدود التجاوز، والرتابة
- توفر `EliasFanoRef` للاستعارة المباشرة للبايتات المُتسلسلة، من دون تخصيص ذاكرة إضافي أو متطلبات محاذاة
- تطبيق Rust آمن بالكامل، من دون أي استخدام لـ `unsafe`

## مثال على الاستخدام

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // إنشاء سلسلة إزاحات غير متناقصة، مثل مواضع كتل SST أو القوائم المقلوبة.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // القراءة العشوائية والاستعلام عن العنصر التالي.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // القراءة العشوائية دفعةً واحدة.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // إنشاء عرض عديم النسخ مباشرةً من البايتات المُتسلسلة.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## وصف الواجهات

- `EliasFano`: بنية الترميز وفك الترميز التي تمتلك التخزين الأساسي، وتوفر `from_sorted` و`from_bytes` و`to_bytes` و`encode_to` و`as_ref` و`get` و`get_batch` و`next_geq` و`iter` و`len` و`is_empty` و`max_val` و`bytes` و`bits_per_entry`
- `EliasFanoRef`: عرض للقراءة فقط عديم النسخ، مبني على بايتات مُتسلسلة أو على `EliasFano`، ويوفر `from_bytes` و`get` و`get_batch` و`next_geq` و`iter` و`len` و`is_empty` و`max_val`
- `Iter`: مُكرِّر يمر على جميع القيم بالترتيب، ويُنفِّذ `Iterator` و`ExactSizeIterator`
- `Error`: تعداد الأخطاء المُرجع عند فشل الترميز أو التحقق، ويُنفِّذ `Display` و`core::error::Error`
