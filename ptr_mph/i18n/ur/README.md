# ptr_mph

استاتیک منفرد کلیدوں کے مجموعے کے لیے PtrHash کم از کم مثالی ہیش لائبریری، `no_std` اور زیرو کاپی بروج ویوز سپورٹ کرتی ہے؛ [eliasfano](https://crates.io/crates/eliasfano) کے ذریعے اوورفلو ری مپنگ کو کمپریس کرتی ہے، [ihash](https://crates.io/crates/ihash) کے ذریعے بایت کلید ہیشنگ فراہم کرتی ہے، اور [fearless_simd](https://crates.io/crates/fearless_simd) کے ذریعے بچھ ہیش مکسنگ اور گائیڈ ویلیو کیلکولیشن کو تیز کرتی ہے۔

لغت انڈیکس، استاتیک روٹنگ ٹیبل، اور صرف پڑھنے کے قابل کلید-ویلیو اسنیشاٹ جیسے منظرناموں کے لیے موزوں ہے جہاں کم میموری فٹ پرنٹ اور مستقل وقت میں مقام تلاش کرنا مطلوب ہو۔

${ ./bench.md }

## خصوصیات

- مقررہ چوڑائی والی گائیڈ ویلیوز اور 60/30 جھکاؤ والی بکٹ تقسیم اپناتی ہے، بڑے بکٹس کو ترجیحی طور پر رکھا جاتا ہے اور محدود کاکوچو ڈرائیو آؤٹ کے ساتھ استعمال ہوتا ہے
- اوورفلو سلاٹس کو [eliasfano](https://crates.io/crates/eliasfano) کے ذریعے مونوٹون غیر گھٹتی ہوئی سیریز کے طور پر انکوڈ کیا جاتا ہے، جو زیرو کاپی بروج کوئریز سپورٹ کرتا ہے
- تعمیر کے مرحلے پر ڈپلیکیٹ ہیشز کی شناخت کرکے ان پٹ کو مسترد کیا جاتا ہے، تاکہ خاموش تصادم سے بچا جا سکے
- سیریلائزیشن فارمیٹ میں میجک نمبر اور ورژن ویلیڈیشن شامل ہے؛ ڈیکوڈنگ کے مرحلے میں ہیڈر فیلڈز، لمبائی کی حدود اور ری مپنگ ویلیو رینج کی سختی سے تصدیق کی جاتی ہے
- `PtrMphRef` فراہم کرتی ہے جو سیریلائزڈ بایتس کو براہِ راست بروج کرتی ہے، بغیر کسی اضافی میموری الرٹیشن یا الائنمنٹ تقاضے کے
- خالص سیف Rust نفاذ، صفر `unsafe`

## استعمال کی نمائش

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // استاتیک اسٹرنگ کلیدوں کے مجموعے کی بنیاد پر کم از کم مثالی ہیش ٹیبل بنائیں۔
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // تصدیق کریں کہ ہر کلید منفرد طور پر 0..len کے اندر موجود سلاٹ سے منسلک ہے۔
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD کے ذریعے بچھ کوئری انڈیکسز کو مکس کریں۔
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // سیریلائزڈ بایتس سے براہِ راست زیرو کاپی ویو بنائیں۔
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## انٹرفیس کی وضاحت

- `PtrMph`：بنیادی اسٹوریج رکھنے والی کم از کم مثالی ہیش ٹیبل، جو `from_hashes`، `from_keys`، `index_hash`، `index_key`، `index_batch`، `len`، `is_empty`، `bytes`، `bits_per_key`، `to_bytes`، `from_bytes`، `as_ref` فراہم کرتی ہے
- `PtrMphRef`：سیریلائزڈ بایتس یا `PtrMph` پر مبنی زیرو کاپی صرف پڑھنے کے قابل ویو، جو `from_bytes`، `index_hash`، `index_key`، `index_batch`، `len`، `is_empty` فراہم کرتا ہے
- `Error`：تعمیر اور ڈیکوڈنگ میں ناکامی پر واپس کی جانے والی ایرر ایانمریشن، جو `Display` اور `core::error::Error` کو نفاذ کرتی ہے
