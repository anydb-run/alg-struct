# ptr_mph

स्थिर अद्वितीय की-संचांसाठी PtrHash मिनिमम परफेक्ट हॅश लायब्ररी; `no_std` व शून्य-कॉपी उधार-दृश्य समर्थित, [eliasfano](https://crates.io/crates/eliasfano) द्वारे ओव्हरफ्लो रीमॅपिंग संकुचन, [ihash](https://crates.io/crates/ihash) न बाइट-की हॅशिंग, व [fearless_simd](https://crates.io/crates/fearless_simd) साह्याने बॅच हॅश मिक्सिंग व गाइड-व्हॅल्यू गणना वेगवान.

शब्दकोश निर्देशांक, स्थिर रूटिंग टेबल, फक्त-वाचन की-व्हॅल्यू स्नॅपशॉट इत्यादी कमी मेमरी वापर व स्थिर-वेळ स्थान-निर्धारण अपेक्षित प्रकरणांसाठी योग्य.

${ ./bench.md }

## वैशिष्ट्ये

- निश्चित-रूंदी गाइड-व्हॅल्यू व 60/30 विषम बकेट-विभाजन धोरण; मोठे बकेट प्राधान्याने ठेवले व बंधित बुगलू-निर्वासन सह
- ओव्हरफ्लो स्लॉट [eliasfano](https://crates.io/crates/eliasfano) ने एकदिशीय-अपचरती क्रमात कोडित, शून्य-कॉपी उधार-क्वेरी समर्थित
- बिल्ड-वेळी दुप्रती हॅश शोधून इनपुट नाकारले, मौन संघर्ष टाळतो
- सीरियलाइझेशन फॉरमॅटमध्ये जादू-संख्या व आवृत्ती-पडताळणी; डिकोडिंग टप्प्यात हेडर-फील्ड, लांबी-सीमा व रीमॅप-मूल्य-पलायन कडक पडताळले
- `PtrMphRef` सीरियलाइझ्ड बाइट्स थेट उधार घेत, अतिरिक्त मेमरी-आवंटन व समायोजन आवश्यकता नाही
- शुद्ध सुरक्षित Rust अमलबजावणी, शून्य `unsafe`

## वापर-प्रदर्शन

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // स्थिर स्ट्रिंग की-संचावरून मिनिमम परफेक्ट हॅश टेबल तयार करा.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // प्रत्येक की 0..len मधील स्लॉटशी अद्वितीय रेषानुभेदित होते याची पडताळणी करा.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD बॅच-मिश्रणाने क्वेरी-सूचकांक मिळवा.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // सीरियलाइझ्ड बाइट्सवरून थेट शून्य-कॉपी दृश्य तयार करा.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## इंटरफेस-विवरण

- `PtrMph`: मूलभूत स्टोरेज असलेला मिनिमम परफेक्ट हॅश टेबल; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` उपलब्ध
- `PtrMphRef`: सीरियलाइझ्ड बाइट्स किंवा `PtrMph` वर आधारित शून्य-कॉपी फक्त-वाचन दृश्य; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` उपलब्ध
- `Error`: बिल्ड व डिकोड अपयशान परतणारे त्रुटी-निरुपण; `Display` व `core::error::Error` अमलबजावत
