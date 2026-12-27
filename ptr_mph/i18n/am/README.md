# ptr_mph

ለስታቲክ የማይደጋገሙ ቁልፎች ስብስብ የተገኘ የPtrHash ዝቅተኛ ፍጹም ሃሽ ላይብረሪ፤ `no_std`ን እና ዜሮ-ኮፒ የመብረር እይታዎችን ይደግፋል። [eliasfano](https://crates.io/crates/eliasfano)ን ለመጠለያ ሪማፒንግ ማጠናቀቅ፣ [ihash](https://crates.io/crates/ihash)ን ለባይት ቁልፍ ሃሽ፣ እንዲሁም [fearless_simd](https://crates.io/crates/fearless_simd)ን ለቡድን ሃሽ ማዋሃድ እና የመመሪያ እሴት ስሌት ማፋጠን ይጠቀማል።

ለቃላት ኢንዴክሳት፣ ስታቲክ የመንገድ ሰንጠረዦች፣ ለማንበብ ብቻ የቁልፍ–እሴት ስካንዎች፣ እንዲሁም ዝቅተኛ የሜሞሪ ጥቀምን እና በቋሚ ጊዜ ልቀጥን የሚፈልጉ ሌሎች ሁኔታዎች ተስማሚ ነው።

${ ./bench.md }

## ባህሪያት

- ቋሚ ስፋት ያላቸውን የመመሪያ እሴቶች እና 60/30 የተዘበራረቀ የባኬት ስልትን ይጠቀማል፤ ትላልቅ ባኬቶች በቅድሚያ ይቀመጣሉ፣ እንዲሁም በተወሰነ የኩኩልድ ማስወገድ ይደገፋል።
- የመጠለያ ስሎቶች በ[eliasfano](https://crates.io/crates/eliasfano) ወደ ቀጣይነት ያልቀረጸ የሚጨምር ቅደም ተከተል ይመዝገባሉ፣ ዜሮ-ኮፒ የመብረር ጥያቄዎችንም ይደግፋሉ።
- በመገንባት ወቅት የተደጋጋሚ ሃሽ ይለያል እና ግብዓቱን ይውዳል፤ ይህም ምስጢራዊ ግጭቶችን ይከላከላል።
- የሴሪያላይዜሽን ቅርጸቱ የማግኒት ቁጥርን እና የቨርዥን ማረጋገጫን ያካትታል፤ በመልሶ ማንበብ ደረጃ የጭንቅላት ፊልዶችን፣ የረዝመት ወሰኖችን እና የሪማፒንግ እሴት ወሰኖችን በጥብቅ ይፈትሻል።
- `PtrMphRef`ን በማቅረብ ሴሪያላይዝድ ባይቶችን በቀጥታ መብረር ይቻላል፤ ተጨማሪ የሜሞሪ ማስገኘትም ሆነ የማዛወር መስፈርት አያስፈልግም።
- ሙሉ በሙሉ ደህና የሆነ የRust ትግበራ ሲሆን፣ አንድም `unsafe` አይጠቀምም።

## የአጠቃቀም ምሳሌ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ከስታቲክ የስትሪንግ ቁልፎች ስብስብ የተነሳ ዝቅተኛ ፍጹም ሃሽ ሰንጠረዥ ይገንቡ።
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // እያንዳንዱ ቁልፍ በ0..len ውስጥ ያለ ስሎት ወደ ነጥብ እንደሚመደብ ያረጋግጡ።
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // የጥያቄ ኢንዴክሶችን በቡድን ለማዋሃድ SIMD ይጠቀሙ።
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ከሴሪያላይዝድ ባይቶች በቀጥታ ዜሮ-ኮፒ እይታ ይገንቡ።
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## የመገናኛ መግለጫ

- `PtrMph`፡ የመሠረታዊ ማከማቻውን የያዘ ዝቅተኛ ፍጹም ሃሽ ሰንጠረዥ ሲሆን፣ `from_hashes`፣ `from_keys`፣ `index_hash`፣ `index_key`፣ `index_batch`፣ `len`፣ `is_empty`፣ `bytes`፣ `bits_per_key`፣ `to_bytes`፣ `from_bytes` እና `as_ref`ን ይሰጣል።
- `PtrMphRef`፡ በሴሪያላይዝድ ባይቶች ወይም በ`PtrMph` ላይ የተመሠረተ ዜሮ-ኮፒ ለማንበብ ብቻ የሚሆን እይታ ሲሆን፣ `from_bytes`፣ `index_hash`፣ `index_key`፣ `index_batch`፣ `len` እና `is_empty`ን ይሰጣል።
- `Error`፡ በመገንባት ወይም በመልሶ ማንበብ ጊዜ ስህተት ሲኖር የሚመለሰው የስህተት ኢንሱመንት ሲሆን፣ `Display`ን እና `core::error::Error`ን ያግኝ።
