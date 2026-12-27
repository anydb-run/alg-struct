# flat_ht

ডাটাবেছৰ হেছ জয়েন্ট, হেছ এগ্ৰিগেচন আৰু ডিডিউপ্লিকেচন অপাৰেটৰসমূহৰ বাবে ভেক্টৰ-অনুসন্ধান-সংলগ্ন ফ্লেট হেছ টেবুল লাইব্ৰেৰী, সম্পূৰ্ণ সুৰক্ষিত Rust কাৰ্যান্বয়ন আৰু `no_std` সমৰ্থন। [fearless_simd](https://crates.io/crates/fearless_simd) ব্যৱহাৰ কৰি একেবাৰে 16টা নিয়ন্ত্ৰণ বাইট সমান্তৰালভাৱে মিলাই, 7-বিট ফিঙ্গাৰপ্ৰিণ্ট আৰু 87.5% সৰ্বাধিক লোড ফেক্টৰৰ সহায়ত কেছ হিট ঘনত্ব বৃদ্ধি কৰে।

## বৈশিষ্ট্যসমূহ

- 16-ছ্লট ভেক্টৰ নিয়ন্ত্ৰণ গ্ৰুপ: `match_byte`-এ নিয়ন্ত্ৰণ বাইটসমূহ সমান্তৰালভাৱে ফিল্টাৰ কৰে, এটা কেছ লাইন পঢ়িয়েই অধিকাংশ অৱৈধ অনুসন্ধান বাদ দিব পাৰে
- `FlatMultiMap`: অন্তৰ্নিহিত এম্বেডেড ৰ' লিংকড লিষ্ট; বিভিন্ন হেছ ছ্লট অনুসৰি লোড গণনা কৰে। পুনৰাবৃত্ত কীৰ টিল্টে অৰ্থহীন সম্প্ৰসাৰণ ঘটোৱা নাই, 32-বিট ইণ্ডেক্সৰ সীমা অতিক্ৰম কৰিলে স্পষ্ট ত্ৰুটি ঘূৰাই দিয়ে
- `FlatGroupTable`: হেছ এগ্ৰিগেচন আৰু ডিডিউপ্লিকেচনৰ বাবে সংলগ্ন ঘন গ্ৰুপ নম্বৰ বণ্টন কৰে; কী-ডেটা বহিৰ্ভূত কলাম-ভিত্তিক বা মেমৰী-পুল বাফাৰতে থাকে, প্ৰতিলিপিৰ প্ৰয়োজন নাই
- শূন্য `unsafe` কাৰ্যান্বয়ন, `no_std` আৰু `alloc` দুয়োটা সমৰ্থন কৰে

## ব্যৱহাৰৰ উদাহৰণ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // হেছ জয়েন্টৰ নিৰ্মাণ-পক্ষৰ বহুমূল্য মেপিং; পুনৰাবৃত্ত কী আৰু খালী-মূল্য ৰ' সমৰ্থন কৰে।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // হেছ এগ্ৰিগেচন আৰু ডিডিউপ্লিকেচনৰ সংলগ্ন গ্ৰুপ-নম্বৰ টেবুল।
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

## ইণ্টাৰফেচৰ ব্যাখ্যা

- `FlatMultiMap` আৰু `ChainIter`: বহুমূল্য ৰ' লিংকড লিষ্ট হেছ টেবুল আৰু চেইন-ভিত্তিক ইটাৰেটৰ; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` প্ৰদান কৰে
- `FlatGroupTable`: ঘন গ্ৰুপ-নম্বৰ হেছ টেবুল; `find`, `find_or_insert`, `clear` প্ৰদান কৰে
- `match_byte`: 16-বাইট নিয়ন্ত্ৰণ গ্ৰুপৰ ভেক্টৰ মিলান ফাংচন
- `Error`: ইণ্ডেক্স সীমা অতিক্ৰমৰ ত্ৰুটি এনুমেৰেচন
