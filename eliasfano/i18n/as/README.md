# eliasfano

অ-হ্ৰাসমান `u64` অনুক্ৰমৰ বাবে সংকুচিত Elias-Fano এনকোড-ডিকোড লাইব্ৰেৰী, `no_std` আৰু শূন্য-কপি ঋণ-দৃষ্টিভংগী সমৰ্থন কৰে, আৰু [fearless_simd](https://crates.io/crates/fearless_simd)-ৰ জৰিয়তে বৃহৎ পৰিমাণৰ উচ্চ-নিম্ন বিট বিভাজন আৰু পুনৰুদ্ধাৰত ত্বৰান্বিত কৰে।

SST ব্লক অফছেট সূচী, উল্টো-সূচী তালিকা আদি স্থান-সংবেদনশীল ক্ৰমবদ্ধ পূৰ্ণসংখ্যা অনুক্ৰমৰ প্ৰজোলাত উপযোগী।

${ ./bench.md }

## বৈশিষ্ট্য

- বিট-সংকুচিত নিম্ন-বিট এৰে আৰু ইউনাৰী এনকোডিংৰ উচ্চ-বিট বিটমেপ একেলগে সংৰক্ষণ কৰে, স্থান ব্যৱহাৰ তথ্য-তাত্ত্বিক নিম্নসীমাৰ ওচৰত
- নিয়মিতভাৱে নমুনা লোৱা `select1` সূচী, ধ্ৰুৱক সময়ত যাদৃচ্ছিক পঢ়া আৰু দ্ৰুত পৰৱৰ্তী অনুসন্ধান সমৰ্থন কৰে
- ছিৰিয়েলাইজেশ্যন ফৰ্মেটত মেজিক নম্বৰ আৰু সংস্কৰণ যাচাই থাকে, ডিকোডিং প্ৰক্ৰিয়াত দৈৰ্ঘ্য, পেডিং বিট, নমুনা সূচী, অৱৰ্ণন সীমা আৰু একঘাততা কঠোৰভাৱে যাচাই কৰা হয়
- `EliasFanoRef`-এ ছিৰিয়েলাইজ কৰা বাইটসমূহ প্ৰত্যক্ষভাৱে ঋণ কৰি ল'ব পাৰে, অতিৰিক্ত মেমৰি বণ্টন বা অলাইনমেণ্টৰ প্ৰয়োজন নাই
- সম্পূৰ্ণ সুৰক্ষিত Rust কাৰ্যান্বয়ন, `unsafe` শূন্য

## ব্যৱহাৰৰ প্ৰদৰ্শন

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ব্লকৰ অৱস্থান বা উল্টো-সূচী তালিকাৰ দৰে অ-হ্ৰাসমান অফছেট অনুক্ৰম নিৰ্মাণ কৰক।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // যাদৃচ্ছিক পঢ়া আৰু পৰৱৰ্তী অনুসন্ধান।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // বৃহৎ পৰিমাণৰ যাদৃচ্ছিক পঢ়া।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ছিৰিয়েলাইজ কৰা বাইটৰ পৰা প্ৰত্যক্ষভাৱে শূন্য-কপি দৃষ্টিভংগী নিৰ্মাণ কৰক।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ইণ্টাৰফেচৰ বিৱৰণ

- `EliasFano`: অন্তৰ্নিহিত সংৰক্ষণ থকা এনকোড-ডিকোড গঠন, `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` প্ৰদান কৰে
- `EliasFanoRef`: ছিৰিয়েলাইজ কৰা বাইট বা `EliasFano`-ৰ ওপৰত ভিত্তিক শূন্য-কপি কেৱল-পঢ়া দৃষ্টিভংগী, `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` প্ৰদান কৰে
- `Iter`: সকলো সংখ্যা ক্ৰমানুসৰে পৰিভ্ৰমণ কৰা ইটাৰেটৰ, `Iterator` আৰু `ExactSizeIterator` বাস্তৱায়ন কৰে
- `Error`: এনকোডিং আৰু যাচাই বিফল হ'লে ঘূৰাই দিয়া ত্ৰুটি এনামেৰেট, `Display` আৰু `core::error::Error` বাস্তৱায়ন কৰে
