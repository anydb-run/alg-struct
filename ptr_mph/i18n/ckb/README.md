# ptr_mph

کتابخانەیەکی PtrHash بۆ کۆمەڵەی کلیلە یەکێکە جێگیرەکان، کە هاشی تەواوی مینیمەم جێبەجێ دەکات؛ پشتگیری لە `no_std` و بینینی قەرزکردنی بێ‌کۆپیکردن دەکات، بۆ پەستاندنی دووبارە ناساندنی دەرچوونەکان [eliasfano](https://crates.io/crates/eliasfano) بەکاردەهێنێت، لە ڕێگەی [ihash](https://crates.io/crates/ihash) هاشی کلیلە بایتییەکان دابین دەکات و بە یارمەتیی [fearless_simd](https://crates.io/crates/fearless_simd) تێکەڵکردنی هاشی کۆمەڵەیی و هەژمارکردنی بەهای ڕێنیشانەکان خێراتر دەکات.

بۆ دۆخەکانی وەک ئیندێکسی فەرهەنگ، خشتەی ڕێڕەوی جێگیر و وێنەی کلیل‌بەها خوێندنەوەتەنها، کە کەمترین بەکارهێنانی بیرگە و دۆزینەوەی کاتی جێگیر دەخوازن، گونجاوە.

${ ./bench.md }

## تایبەتمەندییەکان

- بەهای ڕێنیشانە پانی‌جێگیرەکان و ستراتیژی دابەشکردنی سەندەوی 60/30 بەکاردەهێنێت؛ سەندەوگە گەورەکان پێشتر دانراون و لەگەڵ دەرکردنی سنووردارکراوی کاکوڵدا کار دەکات.
- شوێنەکانی دەرچوون بە [eliasfano](https://crates.io/crates/eliasfano) وەک زنجیرەیەکی ناکەمبوونەوە کۆد دەکرێن و پشتگیری لە پرسیاری قەرزکردنی بێ‌کۆپیکردن دەکەن.
- لە قۆناغی دروستکردندا دووبارەبوونی هاش دەدۆزێتەوە و هاتووی پێشوو ڕەت دەکاتەوە، بۆ ئەوەی ناکۆکیی بێدەنگ ڕوونەدات.
- فۆرماتی سێریالکردن ژمارەی جادویی و پشکنینی وەشان لەخۆدەگرێت؛ لە قۆناغی دیکۆدکردندا مەیدانی سەرەکی، سنووری درێژی و مەودای بەهاکانی دووبارە ناساندن بە توندی دەپشکنرێت.
- `PtrMphRef` دابین دەکات کە ڕاستەوخۆ بایتە سێریالکراوەکان قەرز بکات، بێ پێویستیی بە دابەشکردنی بیرگەی زیادە یان مەرجی هاوتاکردن.
- جێبەجێکردنێکی تەواو سەلامەتی Rustە، بێ هیچ `unsafe`یەک.

## نموونەی بەکارهێنان

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // خشتەی هاشی تەواوی مینیمم لەسەر بنەمای کۆمەڵەیەکی کلیلە زنجیرەییە جێگیرەکان دروست بکە.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // پشتڕاست بکەرەوە کە هەر کلیلێک بە شێوەیەکی یەکجارا بە شوێنەیەک لە 0..len ناسێندرێتەوە.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD بۆ تێکەڵکردنی کۆمەڵەیی و دۆزینەوەی ئیندێکس بەکاربهێنە.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ڕاستەوخۆ لە بایتە سێریالکراوەکانەوە بینینێکی بێ‌کۆپیکردن دروست بکە.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ڕوونکردنەوەی ڕووکار

- `PtrMph`: خشتەی هاشی تەواوی مینیمم کە هەڵگری هەڵگرتنی بنەڕەتییە و `from_hashes`، `from_keys`، `index_hash`، `index_key`، `index_batch`، `len`، `is_empty`، `bytes`، `bits_per_key`، `to_bytes`، `from_bytes` و `as_ref` دابین دەکات.
- `PtrMphRef`: بینینێکی خوێندنەوەتەنها و بێ‌کۆپیکردنە کە لەسەر بنەمای بایتە سێریالکراوەکان یان `PtrMph` دروست دەبێت؛ `from_bytes`، `index_hash`، `index_key`، `index_batch`، `len` و `is_empty` دابین دەکات.
- `Error`：ئەو ڕیزۆڕی هەڵەیە کە لە کاتی شکستی دروستکردن یان دیکۆدکردندا دەگەڕێتەوە، جێبەجێکەری `Display` و `core::error::Error`
