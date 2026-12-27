# flat_ht

ডেটাবেস হ্যাশ জয়েন্ট, হ্যাশ অ্যাগ্রিগেশন ও ডিডাপ্লিকেশন অপারেটরের জন্য ভেক্টর-প্রোব ফ্ল্যাট হ্যাশ টেবিল লাইব্রেরি; সম্পূর্ণ নিরাপদ Rust বাস্তবায়ন, `no_std` সমর্থিত। [fearless_simd](https://crates.io/crates/fearless_simd) দিয়ে একবারে ১৬টি কন্ট্রোল বাইট সমান্তরালভাবে মিলায়, ৭-বিট ফিঙ্গারপ্রিন্ট ও ৮৭.৫% সর্বোচ্চ লোড ফ্যাক্টরের মাধ্যমে ক্যাশ হিট ঘনত্ব বাড়ায়।

## বৈশিষ্ট্য

- ১৬-স্লট ভেক্টর কন্ট্রোল গ্রুপ: `match_byte` সমান্তরালভাবে কন্ট্রোল বাইট ফিল্টার করে; একবারের ক্যাশ লাইন রিডেই অধিকাংশ অকার্যকর প্রোব বাদ যায়
- `FlatMultiMap`: অন্তর্নিহত ইমবেডেড লাইন-লিংকড লিস্ট; বিভিন্ন হ্যাশ স্লট অনুযায়ী লোড পরিসংখ্যান নেওয়া হয়, পুনরাবৃত্ত কী-কেন্দ্রিক টিল্টে অর্থহীন রিসাইজ হয় না, ৩২-বিট ইনডেক্স সীমা অতিক্রম করলে স্পষ্ট ত্রুটি ফেরত দেয়
- `FlatGroupTable`: হ্যাশ অ্যাগ্রিগেশন ও ডিডাপ্লিকেশনের জন্য টানা ঘন গ্রুপ নম্বর বরাদ্দ করে; কী-ডেটা বাইরের কলামার বা মেমোরি পুল বাফারেই থাকে, কপি করার দরকার নেই
- একটিও `unsafe` ছাড়া বাস্তবায়ন, `no_std` ও `alloc`-এ সমর্থন

## ব্যবহারের উদাহরণ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // হ্যাশ জয়েন্টের বিল্ড পক্ষের মাল্টি-ভ্যালু ম্যাপিং; পুনরাবৃত্ত কী ও NULL-ভ্যালু লাইন সমর্থিত।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // হ্যাশ অ্যাগ্রিগেশন ও ডিডাপ্লিকেশনের টানা গ্রুপ নম্বর টেবিল।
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

## ইন্টারফেস বিবরণ

- `FlatMultiMap` ও `ChainIter`: মাল্টি-ভ্যালু লাইন-লিংকড লিস্ট হ্যাশ টেবিল এবং চেইনড ইটারেটর; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` প্রদান করে
- `FlatGroupTable`: ঘন গ্রুপ নম্বরের হ্যাশ টেবিল; `find`, `find_or_insert`, `clear` প্রদান করে
- `match_byte`: ১৬-বাইট কন্ট্রোল গ্রুপের ভেক্টর ম্যাচিং ফাংশন
- `Error`: ইনডেক্স সীমা-অতিক্রম ত্রুটি এনাম
