# vec_dist

ለ��ክተር ፍለጋ እና ዳታቤዝ ርቀት ስሌት የሚያገለግል ሙርክ-ፕላትፎርም የቪክተር ማዕዘን ኦፔሬተር መጡር፣ ንፁ ደህንነት ያለው Rust ትግልግል `no_std`ን ይደግፋል። በ [fearless_simd](https://crates.io/crates/fearless_simd) የኔመሬት-ቋሽ እና ዜሮ-መቀየሪያ ትንሽ-መጨረሻ ባይት ጥቅሎች ርቀት ዋና-ቅርፁን ያፋግናል፣ ማትሪክስ-ያለብ ቅልጡ ማልሽ-አዳማ ለውጥ እና ሁራም-ቢት ባይናሪ ትንቀጥጣኚ ግምት አዋጇን ይሰጣል።

## ባህሪያት

- ርቀት ዋና-ቅርፆች፡ ማንሃዳን ርቀት፣ ኳድራት ኦይክሊዱያን ርቀት፣ ኦይክሊዱያን ርቀት፣ ውስጣዊ ግብይት፣ ኮዚን ርቀት እና L2 ኖርምን ይሸፍታሉ፣ ትንሽ-መጨረሻ ባይት ጥቅሎችን በቀጥታ የሚያነብዉ ዜሮ-መቀየሪያ ወገንንም ይሰጣሉ
- ማትሪክስ-ያለብ ኦርቶጎናል ሽክሯ፡ `fwht_in_place` የቪክተር ባተርፋሊ ግብይቶችን በመጠቀም ምዕራፍ-ቀልል ቅልጡ ማልሽ-አዳማ ለውጥን በአቀርጃ ያጠናክራል
- ሁራም-ቢት ባይናሪ ትንቀጥጣኚ፡ `BinaryQuantizer` እና `BinaryCode` በወሰኑ የምልክት ምቀያ እና ኦርቶጎናል ሽክሯ ከፍ-ዴም-ሽክላይ ቬክተሮችን ያጭቁላሉ፣ ውስጣዊ ግብይት እና ኳድራት ኦይክሊዱያን ርቀት ያልተጫወተ ግምትን ይሰጣሉ
- ዜሮ `unsafe` ትግልግል፣ `no_std` ከ `alloc` ጋር ይደግፋል

## የመጠቀሚያ ምሳሌ

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // ማትሪክስ-ያለብ ኦርቶጎናል ሽክሯን ያጠቀመ ሁራም-ቢት ባይናሪ ትንቀጥጣኚ ግምት።
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## የግንኙነት መግገጃ

- `l1_f32`፣ `l2_sq_f32`፣ `l2_f32`፣ `dot_f32`፣ `cosine_f32`፣ `l2_norm_f32`፡ ጥቅል-ቪክተር ርቀት ፋንክሽኖች
- `l1_f32_le`፣ `l2_sq_f32_le`፣ `dot_f32_le`፣ `cosine_f32_le`፣ `l2_norm_f32_le`፡ ትንሽ-መጨረሻ ኦሪጅናል ባይት ጥቅሎች ዜሮ-መቀየሪያ ርቀት ፋንክሽኖች
- `fwht_in_place`፡ በአቀርጃ ምዕራፍ-ቀልል ቅልጡ ማልሽ-አዳማ ለውጥ
- `BinaryQuantizer` እና `BinaryCode`፡ ሁራም-ቢት ትንቀጥጣኚ ኮዲንግ እና ግምት መግገጃ
- `Error`፡ ዴም-ሽክላይ ውድቅ፣ ባይት ርዝመት ወጣ እና ባዶ ቬክተር ስህተት ኤኒም
