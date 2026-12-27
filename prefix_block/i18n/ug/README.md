# prefix_block

بەلگىلىك قايتا قوزغىتىش نۇقتىلىرى، ئالدىقى ئارقا قوشۇلما، تەرتىپلىك بۆلەك كودلاش-كوددىن ھالقىلاش كۇتۇپخانىسى؛ `no_std` ۋە نۆل كۆچۈرۈش قەرز كۆرۈنۈشىنى قوللايدۇ.

[eliasfano](https://crates.io/crates/eliasfano) نى ئىشلىتىپ قايتا قوزغىتىش نۇقتىلىرىنىڭ بايت ئوفسېتىنى زىچ ئىندېكسلەيدۇ، [fearless_simd](https://crates.io/crates/fearless_simd) نى ئىشلىتىپ قوشنا ئاچقۇچلارنىڭ ئورتاق ئالدىقى ئۇزۇنلۇقىنى ۋېكتورلاشتۇرۇپ ھېسابلايدۇ؛ SST سانلىق مەلۇمات بۆلەكلىرى ۋە زىچ ئوبيېكت ماتاداتا بۆلەكلىرىگە ماس كېلىدۇ.

${ ./bench.md }

## ئالاھىدىلىكلەر

- يېزىلىدىغان ئاچقۇچلارنىڭ بايت تەرتىپى بويىچە قاتتىق ئېشىپ بېرىشى تەلەپ قىلىنىدۇ، تەكرار ياكى تەرتىپسىز ئاچقۇچلار رەت قىلىنىدۇ
- قايتا قوزغىتىش ئارىلىقى بويىچە تولۇق ئاچقۇچ ۋە ئالدىقى ئارقا قوشۇلما قىسىمنى ساقلايدۇ، ئۆزگىرىشچان ئۇزۇنلۇقتىكى پۈتۈن سان كودلاشى بىلەن بىرلەشتۈرۈپ تەكرارلانغان ئالدىقى بۆلەكنىڭ ئىستېمالىنى ئازايتىدۇ
- قايتا قوزغىتىش نۇقتىلىرىنىڭ بايت ئوفسېتىنى Elias-Fano كودلاش بىلەن ساقلايدۇ، كوددىن ھالقىلاش تەرىپى نۆل كۆچۈرۈش كۆرۈنۈشى ئارقىلىق ئىككىلىك ئىزدەش بىلەن ئورنىنى بەلگىلەيدۇ
- ئاخىرقى قىسمىدا سىن مەگىسى، نەشرى، ساقلىق بەلگىسى ۋە ئۇزۇنلۇق تەكشۈرۈشى بار؛ قىسقارتىلغان، بۇزۇلغان ياكى قانۇنسىز تىزىلما كىرگۈزۈلمىلەرگە خاتا قايتۇرۇپ، قۇلاپ كېتىشنى كەلتۈرۈپ چىقارمايدۇ
- `get` يىغىلما مەيدانىدا ئاجرىتىشسىز ئىزدەپ، قەرز ئېلىنغان قىممەت سىزىقىنى قايتۇرىدۇ؛ ئىككى يۆنىلىشلىك كۇرسور ئارقىلىق تەرتىپلىك ۋە تەتۈر يۆنىلىشلىك ئايلىنىشنى قوللايدۇ
- پۈتۈنلەي بىخەتەر Rust دا ئەمەلگە ئاشۇرۇلغان، ھېچقايسى `unsafe` يوق

## ئىشلىتىش مىسالى

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // بايت تەرتىپى بويىچە قاتتىق ئېشىپ بېرىدىغان كۆپ تەرەپلىك ئوبيېكت ئاچقۇچلىرىنى يېزىش.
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

  // نۆل كۆچۈرۈش ئارقىلىق تەكشۈرۈپ، نۇقتا ئىزدەشنى ئىجرا قىلىش.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // نىشاندىن كىچىك بولمىغان تۇنجى ئاچقۇچنى تېپىپ، ئۇنىڭدىن كېيىنكىلەرگە ئايلىنىش.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ئارايۈز چۈشەندۈرۈشى

- `DEFAULT_RESTART_INTERVAL`: كۆڭۈلدىكى قايتا قوزغىتىش نۇقتىسى ئارىلىقى تۇراقلىقى
- `BlockBuilder`: بۆلەك قۇرغۇچى، `new`、`with_restart_interval`、`push`、`len`、`is_empty`、`finish`、`finish_into` نى تەمىنلەيدۇ
- `BlockRef`: سېرگىلەنگەن بايتلارغا ئاساسلانغان نۆل كۆچۈرۈش پەقەت ئوقۇش كۆرۈنۈشى، `from_bytes`、`len`、`is_empty`、`restart_interval`、`get`、`seek`、`iter` نى تەمىنلەيدۇ
- `Cursor`：ئىككى يۆنىلىشلىك كۇرسور، `valid`، `key`، `val`، `advance`، `prev`، `seek_to_first`، `seek_to_last` نى تەمىنلەيدۇ
- `common_prefix_len`：ۋېكتور بۇيرۇقلىرى ئاساسىدا ئىككى بايتلىق قىسىمنىڭ ئەڭ ئۇزۇن ئورتاق ئالدىقى ئۇزۇنلۇقىنى ھېسابلايدۇ
- `Error`：قۇرۇش ۋە تەكشۈرۈشتە مەغلۇپ بولغاندا قايتۇرۇلىدىغان خاتالىق سانلىق تۈرى، `Display` ۋە `core::error::Error` نى ئەمەلگە ئاشۇرىدۇ
