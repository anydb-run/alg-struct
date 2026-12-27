# prefix_block

کتابخانەی کۆدکردن و کۆدشکاندنی بلۆکە ڕیزبەندییەکانی پێشەکییە زیادبووەکانی خاڵە دووبارەدەستپێکردنەوەیە دیاریکراوەکان، کە پشتگیری لە `no_std` و بینینی قەرزکراوی بێ‌کۆپیکردن دەکات.

بە [eliasfano](https://crates.io/crates/eliasfano) ئۆفسێتی بایتی خاڵەکانی دووبارەدەستپێکردنەوە بە شێوەی پچڕاو نیشانە دەکات، بە [fearless_simd](https://crates.io/crates/fearless_simd) درێژیی پێشەکیی هاوبەشی کلیلە دراوسێکان بە شێوەی ڤێکتەری حیساب دەکات؛ گونجاوە بۆ بلۆکەکانی داتای SST و بلۆکەکانی مێتاداتای پچڕاوی ئۆبژە.

${ ./bench.md }

## تایبەتمەندییەکان

- بە توندی داوا دەکات کلیلە نووسراوەکان بە ڕیزبەندی بایتی زیادبوون بنووسرێن؛ کلیلە دووبارەبووەکان یان کلیلە ڕیزبەندی‌لەدەرچووەکان ڕەت دەکاتەوە
- بەپێی ماوەی دووبارەدەستپێکردنەوە، کلیلە تەواوەکان و پاشگرە زیادبووەکانی پێشەکی هەڵدەگرێت؛ بە یەکخستنی کۆدکردنی ژمارە گۆڕاوەکان خەرجیی پێشەکییە دووبارەبووەکان کەم دەکاتەوە
- بە کۆدکردنی Elias-Fano ئۆفسێتی بایتی خاڵەکانی دووبارەدەستپێکردنەوە هەڵدەگرێت؛ لای کۆدشکێنەر بە بینینی بێ‌کۆپیکردن شوێن بدۆزێتەوە
- لە کۆتایییدا ژمارەی جادویی، وەشان، ئاماژەی پارێزراو و پشکنینی درێژی هەیە؛ بۆ هاتووی پچڕاو، خراپ یان ڕێکخستنی نایاسایی، هەڵە دەگەڕێنێتەوە و نەهێڵیت کڕاش بکات
- `get` بێ هیچ دابەشکردنێکی هیپ گەڕان دەکات و سلایسێکی بە قەرز وەرگیراو دەگەڕێنێتەوە؛ کورسەرێکی دوولایەنەش دابین دەکات بۆ گەڕانی پێشەوە و پاشەوە
- جێبەجێکردنێکی تەواو سەلامەتی Rust، بە بێ هیچ `unsafe`

## نموونەی بەکارهێنان

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // کلیلەکانی ئۆبژەی چەند-کڕیار بنووسە، بە ڕیزبەندی بایتی زیادبوونی سەخت.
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

  // بە بێ‌کۆپیکردن پشتڕاستی بکەرەوە و گەڕانی خاڵی جێبەجێ بکە.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // یەکەم کلیل کە گەورەتر یان یەکسانە بە ئامانج بدۆزەوە و بەرەو پاشەوە بگەڕێ.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ڕوونکردنەوەی ڕووکارەکان

- `DEFAULT_RESTART_INTERVAL`：نەگۆڕی پێکەوەدراوی ماوەی نێوان خاڵەکانی دووبارەدەستپێکردنەوە
- `BlockBuilder`：دروستکەری بلۆک؛ `new`، `with_restart_interval`، `push`، `len`، `is_empty`، `finish` و `finish_into` دابین دەکات
- `BlockRef`：بینینێکی تەنهاخوێندنەوەی بێ‌کۆپیکردن، پشت بە بایتە سێریالکراوەکان دەبەستێت؛ `from_bytes`، `len`، `is_empty`، `restart_interval`، `get`، `seek` و `iter` دابین دەکات
- `Cursor`：کورسەرێکی دوولایەنە؛ `valid`، `key`، `val`، `advance`، `prev`، `seek_to_first` و `seek_to_last` دابین دەکات
- `common_prefix_len`：بە پشتبەستن بە ڕاسپاردە ڤێکتەرییەکان، درێژیی درێژترین پێشەکیی هاوبەشی نێوان دوو سلایزی بایت حیساب دەکات
- `Error`：ئەنومێرەی هەڵەیەی کە لە کاتی شکستی دروستکردن و پشتڕاستکردنەوەدا دەگەڕێتەوە، `Display` و `core::error::Error` جێبەجێ دەکات
