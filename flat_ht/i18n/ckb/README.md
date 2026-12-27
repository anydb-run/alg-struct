# flat_ht

کتێبخانەی تابلۆی هاشی فلات بۆ دۆزینەوەی ڤێکتەری لە داتابەیس، ئاماندگەل هاش‌جۆین، هاش‌ئاگریگەیت و لابردنی دووبارە؛ جێبەجێکردنێکی تەواو سەلامەت بە Rust و پشتگیری لە `no_std`. بە یارمەتیی [fearless_simd](https://crates.io/crates/fearless_simd) هەر جارێک 16 بایتی کۆنترۆڵ بە شێوەی هاوتەریب دەگونجێنرێت؛ بە تێکەڵکردنی فینگەرپڕینتی 7 بیت و ڕێژەی بارکردنی زۆرینەی 87.5% چڕیی هیتی کش بڵێز بەرز دەکاتەوە.

## تایبەتمەندییەکان

- گرووپی کۆنترۆڵی ڤێکتەری 16-سڵۆت: `match_byte` بە شێوەی هاوتەریب بایتەکانی کۆنترۆڵ دەپاڵاوتێت؛ بە خوێندنەوەی تەنها یەک هێڵی کش زۆربەی دۆزینەوەی نادروست لەناو دەبات
- `FlatMultiMap`: لیستی ڕیزە ناوخۆیی هەسبکراوی تێدا هەیە؛ بارکردنی هەر سڵۆتێکی هاش بە جیا هەژمار دەکات، لاربوونی کلیلە دووبارەکان وای ناکات فراوانکردنەوەی بێ‌مانا ڕوو بدات، ئەگەر سنووری ئیندێکسی 32 بیت تێپەڕێت هەڵەیەکی ڕوون دەگەڕێنێتەوە
- `FlatGroupTable`: بۆ هاش‌ئاگریگەیت و لابردنی دووبارەکان ژمارەی گرووپی بەردەوام و چڕ دابەش دەکات؛ داتای کلیلەکان لە ستوونی دەرەوە یان لە بافەری پێلەکی بیرگە دەمێنێتەوە و پێویست بە کۆپیکردن نییە
- جێبەجێکردنێکی بێ `unsafe`، پشتگیری لە `no_std` لەگەڵ `alloc`

## نموونەی بەکارهێنان

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // مەپێکی فرەنرخ لە لای دروستکردنی هاش‌جۆین، کە کلیلە دووبارەکان و ڕیزە بەتاڵەکان پشتگیری دەکات.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // تابلۆی ژمارەی گرووپی بەردەوام بۆ هاش‌ئاگریگەیت و لابردنی دووبارەکان.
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

## ڕوونکردنەوەی ڕووکارەکان

- `FlatMultiMap` و `ChainIter`: تابلۆی هاشی فرەنرخ بە لیستی ڕیز و ئایترەتەری زنجیرەیی؛ `push_many`، `lookup`، `probe`، `probe_batch`، `clear` و `release` دابین دەکەن
- `FlatGroupTable`: تابلۆی هاشی ژمارەی گرووپی چڕ؛ `find`، `find_or_insert` و `clear` دابین دەکات
- `match_byte`: فانکشنی دۆزینەوەی ڤێکتەری بۆ گرووپی کۆنترۆڵی 16 بایت
- `Error`: ئەنومێرەیشنەکەی هەڵەی تێپەڕاندنی سنووری ئیندێکس
