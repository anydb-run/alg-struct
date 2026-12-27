# eliasfano

کتەبخانەیەکی پێچراو بۆ کۆدکردن و کۆدشکاندنی ئیلیاس-فانۆ بۆ زنجیرەی `u64` یەکئاڕاستە و نەداڕشتوو؛ پشتگیری `no_std` و بینینی قەرزکراوی بێکۆپیکردن، و بە [fearless_simd](https://crates.io/crates/fearless_simd) خێرایی جیاکردنەوە و گەڕاندنەوەی بەشە بەرز و نزمەکان بە شێوەی کۆمەڵی.

گونجاوە بۆ دۆخە هەستیارەکانی بۆشایی وەک نیشاندەری ئۆفستی بلۆکەکانی SST، لیستی پێچەوانە، و زنجیرە ژمارە ڕیزبەندەکان.

${ ./bench.md }

## تایبەتمەندییەکان

- هەڵگرتنی تێکەڵاوی زنجیرەی نزمی پێچراوی بیت و نەخشەی بیتیی یەکەیی بۆ بەشە بەرزەکان؛ بۆشاییەکە نزیک سنووری خوارەوەی تیۆری زانیارییە
- نموونەگرتنی ماوەیی نیشاندەری `select1`، پشتگیری خوێندنەوەی هەڕەمەکی بە کاتی جێگیر و گەڕانی خێرای بۆ دواترین
- شێوازی ڕیزبەندی ژمارەی جادویی و پشکنینی وەشان لەخۆدەگرێت؛ لە قۆناغی کۆدشکاندندا درێژی، بیتەکانی پڕکردنەوە، نیشاندەری نموونە، سنوورەکانی تێپەڕین و یەکئاڕاستەبوون بە توندی دەپشکرێن
- `EliasFanoRef` پێشکەش دەکات بۆ قەرزدانێکی ڕاستەوخۆی بایتە ڕیزبەندیکراوەکان، بێ پێویستی دابەشکردنی بیرگەی زیادە یان ڕیزبەندی
- جێبەجێکردنێکی تەواو سەلامەتی Rust، بەبێ هیچ `unsafe`ـی

## نموونەی بەکارهێنان

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // زنجیرەی یەکئاڕاستە و نەداڕشتوو ی ئۆفستەکان دروست بکە، وەک شوێنی بلۆکەکانی SST یان لیستی پێچەوانە.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // خوێندنەوەی هەڕەمەکی و گەڕان بۆ دواترین.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // خوێندنەوەی هەڕەمەکی بە شێوەی کۆمەڵی.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ڕاستەوخۆ لە بایتە ڕیزبەندیکراوەکانەوە بینینێکی بێکۆپیکردن دروست بکە.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ڕوونکردنەوەی ڕووکارەکان

- `EliasFano`：پێکهاتەی کۆدکردن و کۆدشکاندن کە هەڵگری بنەڕەتییە؛ `from_sorted`، `from_bytes`، `to_bytes`، `encode_to`، `as_ref`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty`، `max_val`، `bytes`، `bits_per_entry` پێشکەش دەکات
- `EliasFanoRef`：بینینێکی تەنهاخوێندنەوە و بێکۆپیکردن کە لەسەر بایتە ڕیزبەندیکراوەکان یان `EliasFano` دامەزراوە؛ `from_bytes`، `get`، `get_batch`، `next_geq`، `iter`، `len`، `is_empty`، `max_val` پێشکەش دەکات
- `Iter`：تکرارکەرێک بۆ پەڕینی ڕیزبەندی هەموو بەهاکان؛ `Iterator` و `ExactSizeIterator` جێبەجێ دەکات
- `Error`：ژمێری هەڵەی کە لە کاتی شکستی کۆدکردن یان پشکنین دەگەڕێتەوە؛ `Display` و `core::error::Error` جێبەجێ دەکات
