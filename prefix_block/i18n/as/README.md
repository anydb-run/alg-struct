# prefix_block

নিৰ্দিষ্ট পুনৰাৰম্ভ বিন্দুৰ পূৰ্বসৰ্গ-বৃদ্ধি ক্ৰমযুক্ত ব্লক এন'ক'ড/ডিক'ড' লাইব্ৰেৰী, যিয়ে `no_std` আৰু ৰো-কপাই ব'ৰ' দৃষ্টিকোণ সমৰ্থন কৰে।

[eliasfano](https://crates.io/crates/eliasfano) ব্যৱহাৰ কৰি পুনৰাৰম্ভ বিন্দুৰ বাইট অপফেছৰৰ সংকোচিত সূচকীকৰণ, [fearless_simd](https://crates.io/crates/fearless_simd) ব্যৱহাৰ কৰি সন্নিধান কীৰ সাধাৰণ পূৰ্বসৰ্গ দৈৰ্ঘ্যৰ ভেক্টৰাইজড গণনা, SST ডাটা ব্লক আৰু সংকোচিত আইটেম মেটাডাটা ব্লকৰ বাবে উপযুক্ত।

${ ./bench.md }

## বৈশিষ্ট্য

- লিখা কীবোৰ বাইট ক্ৰমে কঠোৰভাৱে বৃদ্ধিশীল হোৱাটো জৰুৰী, পুনৰাবৃত্ত বা অক্ৰম কী প্ৰত্যাখ্যা কৰা হয়
- পুনৰাৰম্ভ অন্তৰাল মতে সম্পূৰ্ণ কী আৰু পূৰ্বসৰ্গ-বৃদ্ধি পিছভাগ সংৰক্ষণ, চল-দৈৰ্ঘ্য অংক এন'ক'ডিং জুৰি পুনৰাবৃত পূৰ্বসৰ্গৰ খৰচ হ্ৰাস
- Elias-Fano এন'ক'ডিং ব্যৱহাৰ কৰি পুনৰাৰম্ভ বিন্দুৰ বাইট অপফেছৰ, ডিক'ড' আঙত ৰো-কপাই দৃষ্টিকোণৰে বাই-স'ৰ্চ সনাক্তকৰণ
- পিছভাগত মা'জিক নম্বৰ, সংস্কৰণ, ৰিজাৰ্ভ ফ্লেগ আৰু দৈৰ্ঘ্য পৰীক্ষা আছে; ছেট, ক্ষতিগ্রস্ত বা অবৈধ বিন্যাসৰ ইনপুটত ত্ৰুটি ঘূৰাই দিয়া হয়, ক্ৰেছ ঘটি নাই
- `get` হী-অ্যালাকেশ্যন বিচাৰ আৰু ব'ৰ'ৰ মান-খণ্ড ঘূৰাই দিয়ে, দ্বি-দিশীয় কাৰ্ছেৰে ক্ৰমগত আৰু প্ৰতি-ক্ৰম পৰ্যটন সমৰ্থন
- শুদ্ধ নিৰাপদ Rust পৰিৱৰ্তন, ৰো `unsafe`

## ব্যৱহাৰ প্ৰদৰ্শন

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // বাইট ক্ৰমে কঠোৰভাৱে বৃদ্ধিশীল বহু-কিৰায়া আইটেম কী লিখা।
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

  // ৰো-কপাই পৰীক্ষা আৰু পইণ্ট-বীচাৰ প্ৰকৃতকৰণ।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // লক্ষ্যৰ সমান বা বৰধৰক প্ৰথম কীত সনাক্ত আৰু পিছলৈ পৰ্যটন।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ইণ্টাৰফেছ বৰ্ণনা

- `DEFAULT_RESTART_INTERVAL`：প্ৰেপোনি পুনৰাৰম্ভ বিন্দুৰ অন্তৰাল ধ্ৰুৱক
- `BlockBuilder`：ব্লক গঠনকাৰী, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` প্ৰদান কৰে
- `BlockRef`：সীকৃতিপূৰ্ণ বাইটৰ ওপৰত ৰো-কপাই কেৱল-পঢ়া দৃষ্টিকোণ, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` প্ৰদান কৰে
- `Cursor`：দ্বি-দিশীয় কাৰ্ছেৰ, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` প্ৰদান কৰে
- `common_prefix_len`：ভেক্টৰ অনুসৰণৰ ভিত্তিত দুটা বাইট খণ্ডৰ সৰ্বাধিক সাধাৰণ পূৰ্বসৰ্গ দৈৰ্ঘ্য গণনা
- `Error`：গঠন আৰু পৰীক্ষা ব্যর্থতাত ঘূৰাই দিয়া ত্ৰুটি এনুম, `Display` আৰু `core::error::Error` প্ৰতিষ্ঠা কৰে
