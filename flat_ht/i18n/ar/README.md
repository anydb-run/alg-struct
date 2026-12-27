# flat_ht

مكتبة جداول هاش مسطحة للكشف المتجهي موجهة نحو عمليات الربط بالهاش والتجميع بالهاش وإزالة التكرارات في قواعد البيانات، مُنفَّذة بالكامل بلغة Rust الآمنة وتدعم `no_std`. تُجري مطابقة متوازية لستة عشر بايت تحكم في المرة الواحدة بفضل [fearless_simd](https://crates.io/crates/fearless_simd)، مع استخدام بصمات بسبعة بتات ونسبة استغلال قصوى 87.5% لتعزيز كثافة إصابات ذاكرة التخزين المؤقت.

## الميزات

- مجموعات تحكم متجهة بسعة 16 خانة: تُستخدم `match_byte` لتصفية بايتات التحكم بشكل متوازٍ، حيث تكفي قراءة واحدة لسطر ذاكرة التخزين المؤقت لاستبعاد الغالبية العظمى من عمليات الكشف غير الصالحة
- `FlatMultiMap`: جدول هاش مدمج بسلاسل صفوف داخلية، يُحصي الحمل بناءً على خانات الهاش المختلفة؛ ولا يؤدي انحياز المفاتيح المكررة إلى توسعات غير مجدية، كما يُرجع خطأً صريحًا عند تجاوز حد الفهرس ذي 32 بت
- `FlatGroupTable`: يخصص أرقام مجموعات متتالية ومكتظة لعمليات التجميع بالهاش وإزالة التكرارات، مع بقاء بيانات المفاتيح في أعمدة خارجية أو مخازن مؤقتة في الذاكرة دون الحاجة إلى نسخها
- تطبيق خالٍ من `unsafe`، ويدعم `no_std` مع `alloc`

## مثال على الاستخدام

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // جانب بناء الربط بالهاش باستخدام خريطة متعددة القيم، مع دعم المفاتيح المكررة وصفوف القيم الفارغة.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // جدول أرقام مجموعات متتالية للتجميع بالهاش وإزالة التكرارات.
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

## وصف الواجهات

- `FlatMultiMap` و`ChainIter`: جدول هاش بسلاسل صفوف متعددة القيم ومُكرِّر تسلسلي، يوفر `push_many` و`lookup` و`probe` و`probe_batch` و`clear` و`release`
- `FlatGroupTable`: جدول هاش بأرقام مجموعات مكتظة، يوفر `find` و`find_or_insert` و`clear`
- `match_byte`: دالة مطابقة متجهة لمجموعة تحكم من 16 بايت
- `Error`: تعداد أخطاء ناتج عن تجاوز حد الفهرس
