# ptr_mph

স্থায়ী অনন্য কী-সমষ্টিৰ বাবে ডিজাইন কৰা PtrHash ন্যূনতম-পৰিপূৰ্ণ হেচ লাইব্ৰেৰী; ই `no_std` আৰু শূন্য-কপি ঋণ-দৃষ্টিভংগী সমৰ্থন কৰে, অতিৰিক্ত মেপিং কম্প্ৰেছ কৰিবলৈ [eliasfano](https://crates.io/crates/eliasfano) ব্যৱহাৰ কৰে, [ihash](https://crates.io/crates/ihash)ৰ জৰিয়তে বাইট-কী হেচ প্ৰদান কৰে, আৰু [fearless_simd](https://crates.io/crates/fearless_simd)ৰ সহায়ত গোটেই হেচ মিশ্ৰণ তথা গাইড-মান গণনা ত্বৰান্বিত কৰে।

ডিক্চনাৰী ইনডেক্স, স্থায়ী ৰুটিং টেবুল, কেৱল-পঢ়া কী-ভেল্যু স্নেপশ্বট আদি কম মেমৰি ব্যৱহাৰ আৰু ধ্ৰুৱ-সময়ৰ স্থান-নিৰ্ণয় লক্ষ্য কৰা পৰিস্থিতিৰ বাবে উপযোগী।

${ ./bench.md }

## বৈশিষ্ট্যসমূহ

- স্থিৰ-প্ৰস্থৰ গাইড-মান আৰু 60/30 বিচ্যুতি-ভিত্তিক বাকেট কৌশল ব্যৱহাৰ কৰে; ডাঙৰ বাকেটসমূহক অগ্ৰাধিকাৰেৰে স্থাপন কৰি সীমাবদ্ধ কুক্কুট-পাখি বহিষ্কাৰণৰ সৈতে সমন্বয় কৰে।
- অতিৰিক্ত স্লটসমূহক [eliasfano](https://crates.io/crates/eliasfano)ৰ জৰিয়তে একঘাত অ-হ্ৰাসমান অনুক্ৰম হিচাপে এনকোড কৰে আৰু শূন্য-কপি ঋণ-দৃষ্টিভংগীৰ অনুসন্ধান সমৰ্থন কৰে।
- নিৰ্মাণ সময়ত পুনৰাবৃত্ত হেচ চিনাক্ত কৰি ইনপুট প্ৰত্যাখ্যান কৰে, যাতে নীৰৱ সংঘাত নঘটে।
- ছিৰিয়েলাইজেচন ফৰ্মেটত মেজিক নম্বৰ আৰু সংস্কৰণ যাচাই অন্তৰ্ভুক্ত; ডিকোডিং পৰ্যায়ত হেডাৰ ক্ষেত্ৰ, দৈৰ্ঘ্য-সীমা আৰু পুনৰ্মেপন মানৰ পৰিসৰ কঠোৰভাৱে যাচাই কৰে।
- `PtrMphRef` প্ৰদান কৰে, যিয়ে ছিৰিয়েলাইজ কৰা বাইটসমূহ প্ৰত্যক্ষভাৱে ঋণ ল'ব পাৰে আৰু অতিৰিক্ত মেমৰি বণ্টন বা অলাইনমেণ্টৰ প্ৰয়োজন নহয়।
- সম্পূৰ্ণ সুৰক্ষিত Rust কাৰ্যান্বয়ন, কোনো `unsafe` নাই।

## ব্যৱহাৰৰ উদাহৰণ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // স্থায়ী ষ্ট্ৰিং-কী সমষ্টিৰ ভিত্তিত ন্যূনতম-পৰিপূৰ্ণ হেচ টেবুল নিৰ্মাণ কৰক।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // প্ৰতিটো কী 0..len-ৰ ভিতৰত থকা এটা স্লটলৈ অনন্যভাৱে মেপ হয় বুলি যাচাই কৰক।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ব্যৱহাৰ কৰি গোটেই অনুসন্ধান-ইনডেক্স মিশ্ৰণ কৰক।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ছিৰিয়েলাইজ কৰা বাইটৰ পৰা প্ৰত্যক্ষেই শূন্য-কপি দৃষ্টিভংগী নিৰ্মাণ কৰক।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ইণ্টাৰফেচৰ বিৱৰণ

- `PtrMph`: অন্তৰ্নিহিত সঞ্চয় থকা ন্যূনতম-পৰিপূৰ্ণ হেচ টেবুল; ই `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` প্ৰদান কৰে।
- `PtrMphRef`: ছিৰিয়েলাইজ কৰা বাইট বা `PtrMph`ৰ ভিত্তিত নিৰ্মিত শূন্য-কপি কেৱল-পঢ়া দৃষ্টিভংগী; ই `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` প্ৰদান কৰে।
- `Error`: নিৰ্মাণ আৰু ডিকোডিং বিফল হ'লে ঘূৰাই দিয়া ত্ৰুটি এনামেৰেট; ই `Display` আৰু `core::error::Error` বাস্তৱায়িত কৰে।
