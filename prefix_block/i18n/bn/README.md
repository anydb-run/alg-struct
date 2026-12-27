# prefix_block

নির্ধারিত পুনরারম্ভ বিন্দু, উপসর্গ-ইনক্রিমেন্টাল ক্রমবদ্ধ ব্লক এনকোডিং-ডিকোডিং লাইব্রেরি, যা `no_std` ও জিরো-কপি ব্যোরিং ভিউ সমর্থন করে।

[eliasfano](https://crates.io/crates/eliasfano) দিয়ে পুনরারম্ভ বিন্দুর বাইট অফসেটের কোম্প্যাক্ট ইনডেক্স তৈরি এবং [fearless_simd](https://crates.io/crates/fearless_simd) দিয়ে পার্শ্ববর্তী কীর শেয়ারড উপসর্গ দৈর্ঘ্য ভেক্টরাইজডভাবে গণনা করা হয়; এটি SST ডেটা ব্লক ও কোম্প্যাক্ট অবজেক্ট মেটাডেটা ব্লকের জন্য উপযুক্ত।

${ ./bench.md }

## বৈশিষ্ট্য

- লেখার কী-গুলো বাইট ক্রমে কঠোরভাবে বর্ধমান হতে হবে; পুনরাবৃত্ত বা অক্রমিক কী প্রত্যাখ্যান করা হয়
- পুনরারম্ভ ব্যবধান অনুযায়ী সম্পূর্ণ কী ও উপসর্গ-ইনক্রিমেন্টাল পরিশিষ্ট সংরক্ষণ; ভ্যারিয়েবল-লেন্থ ইনটিজার এনকোডিংয়ে পুনরাবৃত্ত উপসর্গের ওভারহেড কমায়
- Elias-Fano দিয়ে পুনরারম্ভ বিন্দুর বাইট অফসেট এনকোড করা হয়; ডিকোডার জিরো-কপি ভিউ দিয়ে বাইনারি সার্চে অবস্থান শনাক্ত করে
- শেষে ম্যাজিক নম্বর, সংস্করণ, সংরক্ষিত ফ্ল্যাগ ও দৈর্ঘ্য যাচাই রয়েছে; কাটা, ক্ষতিগ্রস্ত বা অবৈধ লেআউটের ইনপুটে ক্র্যাশ ছাড়াই ত্রুটি ফেরত দেয়
- `get` হিপ-বিহীন সার্চ করে ব্যোরিং ভ্যালু স্লাইস ফেরত দেয়; দ্বিমুখী কার্সর দিয়ে ক্রমিক ও বিক্রমিক ট্র্যাভার্স সমর্থন করে
- সম্পূর্ণ নিরাপদ Rust বাস্তবায়ন, শূন্য `unsafe`

## ব্যবহারের উদাহরণ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // বাইট ক্রমে কঠোরভাবে বর্ধমান মাল্টি-টেন্যান্ট অবজেক্ট কী লেখা।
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

  // জিরো-কপি যাচাই করে পয়েন্ট লুকআপ করা।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // লক্ষ্যের সমান বা তার চেয়ে বড় প্রথম কীটি শনাক্ত করে তার পরে ট্র্যাভার্স করা।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ইন্টারফেস বিবরণ

- `DEFAULT_RESTART_INTERVAL`: পুনরারম্ভ বিন্দুর ডিফল্ট ব্যবধানের ধ্রুবক
- `BlockBuilder`: ব্লক বিল্ডার; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` সরবরাহ করে
- `BlockRef`: সিরিয়ালাইজড বাইটভিত্তিক জিরো-কপি রিড-ওনলি ভিউ; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` সরবরাহ করে
- `Cursor`: দ্বিমুখী কার্সর; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` সরবরাহ করে
- `common_prefix_len`: ভেক্টর নির্দেশের ভিত্তিতে দুটি বাইট স্লাইসের সর্বাধিক শেয়ারড উপসর্গ দৈর্ঘ্য গণনা করে
- `Error`: বিল্ডিং ও ভ্যালিডেশন ব্যর্থতায় ফেরত দেওয়া ত্রুটি এনাম; `Display` ও `core::error::Error` ইমপ্লিমেন্ট করে
