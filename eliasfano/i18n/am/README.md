# eliasfano

ለያልቀነሰ ሞኖቶኒክ `u64` ቅደም-ተከተሎች የተዘጋጀ ቀጭን የElias-Fano ኢንኮዲንግ/ዲኮዲንግ ላይብረሪ፤ `no_std`ንና ዜሮ-ኮፒ የብድር እይታዎችን ይደግፋል፣ በ[fearless_simd](https://crates.io/crates/fearless_simd)ም በቡድን የከፍተኛና ዝቅተኛ ቢቶችን ምደባና ማስመለስ ያፋጥናል።

ለSST ብሎክ ኦፍስት ኢንዴክሶች፣ ተገላቢጦት ዝርዝሮች ወዘተ በቦታ ላይ የተጠንከሩ የተደራጉ የቁጥር ቅደም-ተከተል ድርሻዎች ይሰራል።

${ ./bench.md }

## ባህሪያት

- በቢት የተጠቀሰ የዝቅተኛ-ቢቶች ሰንጠረዥ ከዩኒታሪ-ኢንኮዲንግ የከፍተኛ-ቢቶች ቢትማፕ ጋር በመጠመድ ይቀመጣል፤ ቦታውም የመረጃ ንድፈ-ሀሳብን የታችኛውን ወሰን ይጠጋል።
- በየጊዜው `select1` ኢንዴክሶችን ይመዘግባል፤ በቋሚ ጊዜ የዘፈቀደ ማንበስንና ፈጣን ቀጣይ-ፍለጋን ይደግፋል።
- የሴሪያላይዜሽን ቅርጸቱ የማግኘት ቁጥር (magic number) ከቨርዥን ማረጋገጫ ጋር ይመጣል፤ በዲኮዲንግ ደረጃ ርዝመት፣ የሙላት ቢቶች፣ የመመዘኛ ኢንዴክሶች፣ የኦቨርፍሎ ወሰንና ሞኖቶኒክነት በጥብቅ ይረጉጋሉ።
- `EliasFanoRef`ን በማቅረብ የሴሪያላይዝድ ባይቶችን በቀጥታ ማብደር ይቻላል፤ ተጨማሪ የሜሞሪ አሰጣጥ ወይም የማዋቀር መስፈርት አያስፈልግም።
- ሙሉ በሙሉ ደህና የRust ትግበራ፣ ዜሮ `unsafe`።

## የአጠቃቀም ምሳሌ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // እንደ SST ብሎክ ቦታዎች ወይም ተገላቢጦት ዝርዝሮች የሆነ ያልቀነሰ ሞኖቶኒክ የኦፍስት ቅደም-ተከተል ገንባ።
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // በዘፈቀደ ማንበስና ቀጣይ ፍለጋ።
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // በቡድን በዘፈቀደ ማንበስ።
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ከሴሪያላይዝድ ባይቶች በቀጥታ ዜሮ-ኮፒ እይታ ገንባ።
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## የመገናኛ ገለጻ

- `EliasFano`፡ የመሠረታዊ ማከራከሪያ ያለው ኢንኮዲንግ/ዲኮዲንግ መዋቅር፣ `from_sorted`፣ `from_bytes`፣ `to_bytes`፣ `encode_to`፣ `as_ref`፣ `get`፣ `get_batch`፣ `next_geq`፣ `iter`፣ `len`፣ `is_empty`፣ `max_val`፣ `bytes`፣ `bits_per_entry`ን ይሰጣል።
- `EliasFanoRef`፡ በሴሪያላይዝድ ባይቶች ወይም በ`EliasFano` ላይ የተመሠረተ ዜሮ-ኮፒ የማንበብ-ብቻ እይታ፣ `from_bytes`፣ `get`፣ `get_batch`፣ `next_geq`፣ `iter`፣ `len`፣ `is_empty`፣ `max_val`ን ይሰጣል።
- `Iter`፡ ሁሉንም እሴቶችን በቅደም-ተከተል የሚያልፍ ኢተሬተር፣ `Iterator`ን እና `ExactSizeIterator`ን ይፈጽማል።
- `Error`፡ በኢንኮዲንግ ወይም በማረጋገጫ ስኬት ሲከሰት የሚመለሰው የስህተት ኢንሱሜር፣ `Display`ን እና `core::error::Error`ን ይፈጽማል።
