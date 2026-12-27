# flat_ht

ለፀሐጅ ቤት ሃሽ ኮይን፣ ሃሽ ስብስብ እና ድግግሞሽ ማስወገድ ተግባራት የተገደለ የቬክተር ፍለጋ ጠፍጣፋ ሃሽ ጻዕሎ መጽሐፍ፤ ገና ደህንነታዊ Rust አወቀቀል ሲሆን `no_std`ን ይሸግጋል። በ[fearless_simd](https://crates.io/crates/fearless_simd) በአንድ ጊዜ 16 የመቆጣጠሪያ ባቶችን በተመሳሳይ-ጊዜ ምስጋገር ይገናኛል፣ ከ 7 ቢት ፊንግርፕሪንት እና ከ 87.5% ከፍተኛ የክፈት ልኬት ጋር ተዋህዶ የካሽ ግብነት ጥግጽ ይጨምራል።

## ባህሪያት

- 16-ግቤ የቬክተር መቆጣጠሪያ ግሩፕ፦ `match_byte` የመቆጣጠሪያ ባቶችን በተመሳሳይ-ጊዜ ፈጸማ ይጣጥማል፣ አንድ የካሽ መስመር ማግኘት ብቻ በቂ ሆኖ ለአብዛኛዎቹ ገደል ፍለጋዎችን ያስወግዳል
- `FlatMultiMap`፦ ውስጣዊ የገብያ ሥርዓተ-ፍጥነት ሥሪት አለው፣ በተለያዩ ሃሽ ግቤዎች ለሆነ ክፈትን ይገልጻል፣ የተደጋገሙ ቁልፎች ዘንግ በእጅጉ ስፋት አይጎልብጥም፣ ከ 32 ቢት ኢንዴክስ ገደብ በላይ ሲሆን ግልጽ ስህተት ይመልሳል
- `FlatGroupTable`፦ ለሃሽ ስብስብ እና ድግግሞሽ ማስወገድ ቀጣይነት-ገባ ግሩፕ ቁጥሮችን ይመደባሉ፣ የቁልፍ ዳታ በውጫዊ የኮሎን ቅርጽ ወይም የሚሜሞሪ ፖል ቆጣቢያ ውስጥ ብቻ ይቆያል፣ ማጭበርበር አያስፈልግም
- ኛፍ `unsafe` አወቀቀል፣ `no_std` ከ`alloc` ጋር ይሸግጋል

## የመጠቀም ማሳያ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // የሃሽ ኮይን ግንባታ ጎን ብዙ-ዋጋ ማፒንግ፣ የተደጋገሙ ቁልፎችና ባዶ ዋጋ ገጻትን ይሸግጋል።
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // የሃሽ ስብስብ እና ድግግሞሽ ማስወገድ ቀጣይነት-ገባ ግሩፕ ቁጥር ጻዕሎ።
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

## የመገቢያ ማብራሪያ

- `FlatMultiMap` እና `ChainIter`፦ ብዙ-ዋጋ የገብያ ሥርዓተ-ፍጥነት ሃሽ ጻዕሎ እና የሥርዓተ-ፍጥነት አግባሪ፣ `push_many`፣ `lookup`፣ `probe`፣ `probe_batch`፣ `clear`፣ `release` ያቀርባል
- `FlatGroupTable`፦ ገባ ግሩፕ ቁጥር ሃሽ ጻዕሎ፣ `find`፣ `find_or_insert`፣ `clear` ያቀርባል
- `match_byte`፦ 16 ባት የመቆጣጠሪያ ግሩፕ የቬክተር ምስጋገር ስሪት
- `Error`፦ ከኢንዴክስ ገደብ በላይ የሆነ ስህተት ኤንም
