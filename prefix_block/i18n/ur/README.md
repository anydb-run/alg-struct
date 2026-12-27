# prefix_block

قطعی ری اسٹارٹ پوائنٹ پریفکس ڈیلٹا آرڈرڈ بلاک کوڈیک لائبریری، `no_std` اور زیرو کاپی بوڈا ووز سپورٹ کرتی ہے۔

[eliasfano](https://crates.io/crates/eliasfano) کے ذریعے ری اسٹارٹ پوائنٹ بائٹ آف سیٹس کا کمپیکٹ انڈیکس، [fearless_simd](https://crates.io/crates/fearless_simd) سے مل접 کنیوز کے مشترکہ پریفکس لمبائی کا ویکٹرائزڈ حساب، SST ڈیٹا بلاکس اور کمپیکٹ آبجیکٹ میٹا ڈیٹا بلاکس کے لیے موزوں۔

${ ./bench.md }

## خصوصیات

- لکھی گئی کنیوز کی بائٹ آرڈر میں سختی سے اضافی ترتیب کی ضرورت، دوبارہ یا غیر ترتیبی کنیوز کو مسترد
- ری اسٹارٹ انٹروال پر مکمل کنیز اور پریفکس ڈیلٹا سافکسز کا ذخیرہ، ویری ایبل لمبائی انٹیگر انکوڈنگ کے ساتھ دہرائے جانے والے پریفکس اوور ہیڈ میں کمی
- Elias-Fano انکوڈنگ سے ری اسٹارٹ پوائنٹ بائٹ آف سیٹس کا کوڈنگ، ڈی کوڈر جانب زیرو کاپی وو کے ذریعے بائنری سرچ سے مقام کی شناخت
- ٹیل میں میگک نمبر، ورژن، ری سیروڈ فلگز اور لمبائی چیک سم؛ کاٹے ہوئے، خراب یا غیر قانونی لائے آؤٹ ان پٹ پر ایرر ریٹرن، بغیر کریش
- `get` بغیر ہیپ االوکیشن سرچ کرتی ہے اور بوڈا ویلیو اسلائیڈ واپس کرتی ہے، دوطرفہ کرسر سے ترتیبی اور ترتیب کے خلاف ٹریول سپورٹ
- خالص سیف Rust امپلی مینٹیشن، صفر `unsafe`

## استعمال کا مظاہرہ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // بائٹ آرڈر میں سختی سے اضافی ترتیب میں ملٹی ٹیننٹ آبجیکٹ کنیز لکھیں۔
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

  // زیرو کاپی تصدیق اور پوائنٹ لوک اپ کریں۔
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // مقصد سے بڑی یا برابر پہلی کنی کا مقام طے کریں اور آگے کی طرف ٹریول کریں۔
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## انٹرفیس کی وضاحت

- `DEFAULT_RESTART_INTERVAL`: ڈیفالٹ ری اسٹارٹ پوائنٹ انٹروال کانسٹنٹ
- `BlockBuilder`: بلاک بلڈر، `new`، `with_restart_interval`، `push`، `len`، `is_empty`، `finish`، `finish_into` فراہم کرتا ہے
- `BlockRef`: سیریا لائجڈ بائٹس پر مبنی زیرو کاپی ریڈ اونلی وو، `from_bytes`، `len`، `is_empty`، `restart_interval`، `get`، `seek`، `iter` فراہم کرتا ہے
- `Cursor`: دوطرفہ کرسر، `valid`، `key`، `val`، `advance`، `prev`، `seek_to_first`، `seek_to_last` فراہم کرتا ہے
- `common_prefix_len`: ویکٹر انسٹرکٹنز کے ذریعے دو بائٹ اسلائیڈز کی لمبائی ترین مشترکہ پریفکس لمبائی کا حساب
- `Error`: تعمیر اور تصدیق کی ناکامی پر واپس آنے والا ایرر اینم، `Display` اور `core::error::Error` تکمیل
