# eliasfano

مُنکھم غیر گھٹتے ہوئے `u64` سلسلوں کے لیے کمپیکٹ Elias-Fano انکوڈنگ/ڈیکوڈنگ لائبریری، جو `no_std` اور زیرو-کاپی بروج ویوز کی حمایت کرتی ہے اور [fearless_simd](https://crates.io/crates/fearless_simd) کے ذریعے بڑے پیمانے پر اعلیٰ اور نچلے بِٹس کی تقسیم و بحالی کو تیز کرتی ہے۔

SST بلاک آفسیٹ انڈیکسز، معکوس فہرستوں اور دیگر جگہ کے لحاظ سے حساس منظم صحیح عددی سلسلوں کے حالات کے لیے موزوں۔

${ ./bench.md }

## خصوصیات

- بِٹ کمپیکٹ نچلے بِٹس کے اَرے اور یونری کوڈنگ والے اعلیٰ بِٹس کے بِٹ میپ کو ملا کر ذخیرہ کیا جاتا ہے، جس سے جگہ کا استعمال معلوماتی نظریے کی زیریں حد کے قریب رہتا ہے
- `select1` انڈیکس کا باقاعدہ سمپلنگ کیا جاتا ہے، جو مستقل وقت میں بے ترتیب پڑھائی اور تیز بعد والے عنصر کی تلاش کی سہولت دیتا ہے
- سیریلائزیشن فارمیٹ میں میجک نمبر اور ورژن کی تصدیق شامل ہے؛ ڈیکوڈنگ کے مرحلے میں لمبائی، پَیڈ بِٹس، سمپلنگ انڈیکسز، اوورفلو کی حدود اور مُنکھم پنہائی کی سختی سے جانچ کی جاتی ہے
- `EliasFanoRef` سیریلائزڈ بائٹس کو براہِ راست بروج کرنے کی سہولت دیتا ہے، جس کے لیے اضافی میموری الاٹمنٹ یا الائنمنٹ کی ضرورت نہیں ہوتی
- خالص محفوظ Rust نفاذ، جس میں کوئی `unsafe` استعمال نہیں ہوا

## استعمال کی نمائندگی

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // مُنکھم غیر گھٹتے ہوئے آفسیٹ سلسلہ تیار کریں، مثلاً SST بلاکس کی جگہیں یا معکوس فہرستیں۔
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // بے ترتیب پڑھائی اور بعد والے عنصر کی تلاش۔
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // بڑے پیمانے پر بے ترتیب پڑھائی۔
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // سیریلائزڈ بائٹس سے براہِ راست زیرو-کاپی ویو تیار کریں۔
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## انٹرفیس کی وضاحت

- `EliasFano`: بنیادی اسٹوریج رکھنے والا انکوڈنگ/ڈیکوڈنگ ڈھانچہ، جو `from_sorted`، `from_bytes`، `to_bytes`، `encode_to`، `as_ref`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty`، `max_val`، `bytes` اور `bits_per_entry` فراہم کرتا ہے
- `EliasFanoRef`: سیریلائزڈ بائٹس یا `EliasFano` پر مبنی زیرو-کاپی صرف پڑھنے والی ویو، جو `from_bytes`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty` اور `max_val` فراہم کرتی ہے
- `Iter`: تمام اقدار کو ترتیب وار عبور کرنے والا ایٹریٹر، جو `Iterator` اور `ExactSizeIterator` کو نافذ کرتا ہے
- `Error`: انکوڈنگ اور تصدیق میں ناکامی پر واپس کی جانے والی ایرر ایانمریشن، جو `Display` اور `core::error::Error` کو نافذ کرتی ہے
