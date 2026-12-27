# ptr_mph

স্থির অনন্য কী-সেটের জন্য PtrHash ন্যূনতম-পারফেক্ট হ্যাশ লাইব্রেরি; এটি `no_std` ও জিরো-কপি ব্যারো-ভিউ সমর্থন করে, ওভারফ্লো রিম্যাপিং সঙ্কোচনে [eliasfano](https://crates.io/crates/eliasfano) ব্যবহার করে, [ihash](https://crates.io/crates/ihash)-এর মাধ্যমে বাইট-কী হ্যাশিং প্রদান করে এবং [fearless_simd](https://crates.io/crates/fearless_simd)-এর সাহায্যে ব্যাচ হ্যাশ মিক্সিং ও গাইড-মান গণনা ত্বরান্বিত করে।

শব্দকোষ ইনডেক্স, স্থির রাউটিং টেবিল, শুধু-পড়া কী-ভ্যালু স্ন্যাপশটসহ কম মেমোরি ব্যবহার ও ধ্রুবক-সময় অবস্থান নির্ণয়ে দৃষ্টি দেওয়া এমন দৃশ্যের জন্য উপযুক্ত।

${ ./bench.md }

## বৈশিষ্ট্য

- স্থির-প্রস্থের গাইড-মান ও 60/30 বায়াসযুক্ত বাকেটিং কৌশল ব্যবহার করা হয়; বড় বাকেটকে অগ্রাধিকার দিয়ে স্থাপন করা হয় এবং সীমিত কুক্কুট-পাখি অপসারণের সাথে সমন্বয় করা হয়
- ওভারফ্লো স্লটগুলো [eliasfano](https://crates.io/crates/eliasfano)-এর মাধ্যমে একঘাত অ-হ্রাসমান অনুক্রম হিসেবে এনকোড করা হয় এবং জিরো-কপি ব্যারো-কোয়েরি সমর্থন করে
- নির্মাণ পর্যায়ে পুনরাবৃত্ত হ্যাশ শনাক্ত করে ইনপুট প্রত্যাখ্যান করা হয়, যেন নীরবে কোনো সংঘাত না ঘটে
- সিরিয়ালাইজেশন ফরম্যাটে ম্যাজিক নম্বর ও সংস্করণ যাচাই অন্তর্ভুক্ত রয়েছে; ডিকোডিং পর্যায়ে হেডার ফিল্ড, দৈর্ঘ্য-সীমা ও রিম্যাপিং-মানের পরিসর কঠোরভাবে যাচাই করা হয়
- `PtrMphRef` সিরিয়ালাইজড বাইট সরাসরি ব্যারো করার সুযোগ দেয়; অতিরিক্ত মেমোরি বরাদ্দ বা অ্যালাইনমেন্টের প্রয়োজন নেই
- সম্পূর্ণ নিরাপদ Rust বাস্তবায়ন, একটিও `unsafe` নেই

## ব্যবহারের উদাহরণ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // স্থির স্ট্রিং কী-সেটের ভিত্তিতে ন্যূনতম-পারফেক্ট হ্যাশ টেবিল নির্মাণ করুন।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // যাচাই করুন প্রতিটি কী 0..len-এর মধ্যে একটি অনন্য স্লটে ম্যাপ হয়।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ব্যবহার করে ব্যাচ মিক্স করে কোয়েরি ইনডেক্স নির্ণয় করুন।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // সিরিয়ালাইজড বাইট থেকে সরাসরি জিরো-কপি ভিউ তৈরি করুন।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ইন্টারফেস বিবরণ

- `PtrMph`: অন্তর্নিহিত সংরক্ষণার মালিক ন্যূনতম-পারফেক্ট হ্যাশ টেবিল; এটি `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` প্রদান করে
- `PtrMphRef`: সিরিয়ালাইজড বাইট বা `PtrMph`-এর ভিত্তিতে তৈরি জিরো-কপি শুধু-পড়া ভিউ; এটি `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` প্রদান করে
- `Error`: নির্মাণ বা ডিকোডিং ব্যর্থ হলে ফেরত পাঠানো ত্রুটি এনাম; এটি `Display` ও `core::error::Error` বাস্তবায়ন করে
