# ptr_mph

مكتبة PtrHash للهاش المثالي الأدنى موجهة لمجموعات المفاتيح الثابتة الفريدة، وتدعم `no_std` وعروض الاستعارة بدون نسخ، وتستخدم [eliasfano](https://crates.io/crates/eliasfano) لضغط إعادة تعيين التجاوز، وتوفر تجزئة مفاتيح البايتات عبر [ihash](https://crates.io/crates/ihash)، كما تستعين بـ [fearless_simd](https://crates.io/crates/fearless_simd) لتسريع مزج التجزئة الدفعي وحساب القيم الإرشادية.

مناسبة لسيناريوهات مثل فهارس القواميس، وجداول التوجيه الثابتة، ولقطات مفاتيح-قيم للقراءة فقط التي تسعى إلى استهلاك منخفض للذاكرة وتحديد مواقع بزمن ثابت.

${ ./bench.md }

## الميزات

- تعتمد على قيم إرشادية ثابتة العرض واستراتيجية تجميع مائلة بنسبة 60/30، مع إعطاء الأولوية لوضع الدلاء الكبيرة واستخدام طرد cuckoo محدود النطاق
- تُشفَّر خانات التجاوز باستخدام [eliasfano](https://crates.io/crates/eliasfano) كمتتالية غير متناقصة، وتدعم الاستعلامات بالاستعارة بدون نسخ
- تكتشف التجزئات المكررة أثناء البناء وترفض الإدخال، لتجنّب التعارضات الصامتة
- يتضمن تنسيق التسلسل رقمًا سحريًا وتحققًا من الإصدار، مع التحقق الصارم أثناء فكّ التسلسل من حقول الرأس وحدود الطول ونطاق قيم إعادة التعيين
- توفر `PtrMphRef` استعارة مباشرةً لبايتات التسلسل، من دون تخصيص ذاكرة إضافي أو متطلبات محاذاة
- تطبيق Rust آمن بالكامل، من دون أي استخدام لـ `unsafe`

## مثال على الاستخدام

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // بناء جدول هاش مثالي أدنى استنادًا إلى مجموعة ثابتة من مفاتيح النصوص.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // التحقق من أن كل مفتاح يُربط بشكل فريد إلى خانة ضمن النطاق 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // استخدام SIMD لمزج فهارس الاستعلامات دفعيًا.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // إنشاء عرض بدون نسخ مباشرةً من بايتات التسلسل.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## وصف الواجهات

- `PtrMph`: جدول هاش مثالي أدنى يمتلك التخزين الأساسي، ويوفر `from_hashes` و`from_keys` و`index_hash` و`index_key` و`index_batch` و`len` و`is_empty` و`bytes` و`bits_per_key` و`to_bytes` و`from_bytes` و`as_ref`
- `PtrMphRef`: عرض للقراءة فقط بدون نسخ، مبني على بايتات التسلسل أو `PtrMph`، ويوفر `from_bytes` و`index_hash` و`index_key` و`index_batch` و`len` و`is_empty`
- `Error`: تعداد الأخطاء المُرجع عند فشل البناء أو فكّ التسلسل، ويُنفذ `Display` و`core::error::Error`
