# eliasfano

একটি একঘাতভাবে অ-হ্রাসমান `u64` অনুক্রমের জন্য সংকুচিত Elias-Fano এনকোডিং-ডিকোডিং লাইব্রেরি, যা `no_std` এবং জিরো-কপি ব্যোরিং ভিউ সমর্থন করে এবং [fearless_simd](https://crates.io/crates/fearless_simd)-এর মাধ্যমে ব্যাচভিত্তিক উচ্চ-নিম্ন বিট বিভাজন ও পুনর্গঠন ত্বরান্বিত করে।

SST ব্লক অফসেট ইনডেক্স, ইনভার্স ইনডেক্স তালিকা ইত্যাদি স্থান-সংবেদনশীল ক্রমবদ্ধ পূর্ণসংখ্যা অনুক্রমের প্রয়োগে উপযুক্ত।

${ ./bench.md }

## বৈশিষ্ট্য

- বিট-সংকুচিত নিম্ন-বিট অ্যারে এবং ইউনারি কোডযুক্ত উচ্চ-বিট বিটম্যাপের সমন্বিত সংরক্ষণ, স্থান ব্যবহার তথ্য-তাত্ত্বিক নিম্নসীমার কাছাকাছি
- নিয়মিতভাবে নমুনায়িত `select1` ইনডেক্স, ধ্রুব-সময়ের দৈব পড়া এবং দ্রুত পরবর্তী-মান অনুসন্ধান সমর্থন করে
- সিরিয়ালাইজেশন ফরম্যাটে ম্যাজিক নম্বর ও সংস্করণ যাচাই রয়েছে; ডিকোডিং পর্যায়ে দৈর্ঘ্য, প্যাডিং বিট, নমুনা ইনডেক্স, ওভারফ্লো সীমা এবং একঘাততা কঠোরভাবে যাচাই করা হয়
- `EliasFanoRef` প্রদান করে, যা সিরিয়ালাইজড বাইট সরাসরি ব্যোর করতে পারে—অতিরিক্ত মেমোরি বরাদ্দ বা অ্যালাইনমেন্টের প্রয়োজন নেই
- সম্পূর্ণ নিরাপদ Rust বাস্তবায়ন, কোনো `unsafe` নেই

## ব্যবহারের উদাহরণ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // একঘাতভাবে অ-হ্রাসমান অফসেট অনুক্রম তৈরি করুন, যেমন SST ব্লকের অবস্থান বা ইনভার্স ইনডেক্স তালিকা।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // দৈব পড়া এবং পরবর্তী-মান অনুসন্ধান।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ব্যাচভিত্তিক দৈব পড়া।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // সিরিয়ালাইজড বাইট থেকে সরাসরি জিরো-কপি ভিউ তৈরি করুন।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ইন্টারফেস বিবরণ

- `EliasFano`: নিম্নস্তর সংরক্ষণধারী এনকোডিং-ডিকোডিং কাঠামো, যা `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` প্রদান করে
- `EliasFanoRef`: সিরিয়ালাইজড বাইট বা `EliasFano`-ভিত্তিক জিরো-কপি শুধু-পড়া ভিউ, যা `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` প্রদান করে
- `Iter`: ক্রমানুসারে সব মান ট্র্যাভার্স করার ইটারেটর, যা `Iterator` এবং `ExactSizeIterator` বাস্তবায়ন করে
- `Error`: এনকোডিং ও যাচাই ব্যর্থ হলে ফেরত পাঠানো ত্রুটি এনাম, যা `Display` এবং `core::error::Error` বাস্তবায়ন করে
