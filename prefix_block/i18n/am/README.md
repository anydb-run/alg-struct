# prefix_block

ድፍረት-ቅጅ የእንደገና-መጀመሪያ-ነጥብ፣ የፊት-ለ-ፊት-ጭላጭ፣ ቅደም-ተከል-ብሎክ ኮዲክ መጽሄት፤ `no_std` እና ዜሮ-ኮፒ ቦረዖ-ቪው ይደግፋል።

[eliasfano](https://crates.io/crates/eliasfano) በመጠቀም የእንደገና-መጀመሪያ-ነጥብ ባይት ኦፊስቶችን በጥብቅ ማረዳደስ ያደርጋል፤ [fearless_simd](https://crates.io/crates/fearless_simd) በመጠቀም የአጎራባች ነጻዎችን የጋራ ፊት-ለ-ፊት ርዝምን ቬክተራይዝ ድርጊት ያሰላል፤ ለ SST ዳታ ብሎኮች እና ለጥብቅ ኦብጅ ሜታዳታ ብሎኮች ተገቢ ነው።

${ ./bench.md }

## ባህሪያት

- የሚጻወቱ ነጻዎች በባይት ቅደም-ተከል ጠቃሚ እንዲጨምሩ ጠቃሚ ግፊት፤ ድጋፋዊ ወይም ቅደም-ተከል-ያልገቡ ነጻዎችን ይገድባል
- በእንደገና-መጀመሪያ-ጊዜ ፍጹም ነጻዎችን እና የፊት-ለ-ፊት-ጭላጭ ግራ-ጨርሮችን ያስቀምጣል፤ ከለውጥ-ርዝም ኢንቲጀር ኮዲንግ ጋር በማጣመር ድጋፋዊ-ፊት-ለ-ፊት ሪዝ-ክብርን ይቀንሳል
- የእንደገና-መጀመሪያ-ነጥብ ባይት ኦፊስቶችን በ Elias-Fano ኮዲንግ ያስቀምጣል፤ የዲኮዲንግ በጎ ዜሮ-ኮፒ ቪው በመጠቀም ሁለት-ክፍል ፍለጋ ማግኘት ያስችላል
- መጨረሻ ማግክ-ሕሳብ፣ ስሪት፣ የተቆጣጠሩ-ምልክቶች እና ርዝም-ፍተሻ ያሳል፤ የተቆረጠ፣ የተበላሸ ወይም ወጥ-ቅዱ-ሆኖ-ገባ ድርጅት-ገባ-ቁጥጥር ለሆነ ስህተት ይመልሳል ከጥፋት ሳይነካ
- `get` ሄፕ-ማከፋፈያ ያለስ ፍለጋ ያካሄዳል እና የተወሰደ-ዋጋ-ገጽታ ይመልሳል፤ ቅደም-ተከል እና ተገላቢጦሽ-ጎብኝ-መጓዝን የሚደግፍ ሁለት-አቅጣጫዊ ኩርሰር ይሰጣል
- ፍጹም-ደህንነት-ተጠበቀ Rust ማከናወኛ፣ ዜሮ `unsafe`

## አጠቃቀም-ማሳያ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // በባይት-ቅደም-ተከል ጠቃሚ-የሚጨምሩ ብዙ-ጓስቴንት ኦብጅ ነጻዎችን ይጻፍ።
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

  // ዜሮ-ኮፒ ፍተሻ ማካሄድ እና ነጥብ-ፍለጋን ማካሄድ።
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ከግብዝ እጅ ወይም እኩል የሆነ መጀመሪያ ነጻ ገኝ እና ወደ ፊት ጎብኝ።
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## መገቢያ-ማብራሪያ

- `DEFAULT_RESTART_INTERVAL`፡ የግላ የእንደገና-መጀመሪያ-ነጥብ-ጊዜ ፍጹም
- `BlockBuilder`፡ ብሎክ-ግንባታኝ፣ `new`፣ `with_restart_interval`፣ `push`፣ `len`፣ `is_empty`፣ `finish`፣ `finish_into` ይሰጣል
- `BlockRef`፡ በተሰራ-ዳታ ባይቶች ላይ የተመሰረተ ዜሮ-ኮፒ ማንበብ-ብቻ ቪው፣ `from_bytes`፣ `len`፣ `is_empty`፣ `restart_interval`፣ `get`፣ `seek`፣ `iter` ይሰጣል
- `Cursor`፡ ሁለት-አቅጣጫዊ ኩርሰር፣ `valid`፣ `key`፣ `val`፣ `advance`፣ `prev`፣ `seek_to_first`፣ `seek_to_last` ይሰጣል
- `common_prefix_len`፡ በቬክተር ትዕዛዞች ሁለት ባይት-ገጽታዎችን ትልቁ የጋራ ፊት-ለ-ፊት ርዝም ይሰላል
- `Error`፡ ግንባታ እና ፍተሻ አልፈቃ ሲሆን የሚመልሰው ስህተት ኤኩም፣ `Display` እና `core::error::Error` ያለፋል
