# ptr_mph

स्थिर यथामार्ग कुंजी समुच्चयों हेतु PtrHash न्यूनतम परिपूर्ण हैश लाइब्रेरी, जो `no_std` और शून्य-कॉपी उधार व्यू का समर्थन करती है, [eliasfano](https://crates.io/crates/eliasfano) से overflow रीमैपिंग का संपीड़न करती है, [ihash](https://crates.io/crates/ihash) के माध्यम से बाइट-कुंजी हैशिंग प्रदान करती है, और [fearless_simd](https://crates.io/crates/fearless_simd) से बैच हैश मिश्रण एवं गाइड वैल्यू गणना को तेज़ करती है।

शब्दकोश इंडेक्स, स्थिर राउटिंग टेबल, रीड-ओनली की-वैल्यू स्नैपशॉट आदि जैसी स्थितियों के लिए उपयुक्त जहाँ कम मेमोरी उपयोग और स्थिर समय लोकेशन की प्राथमिकता हो।

${ ./bench.md }

## विशेषताएँ

- फिक्स्ड-विड्थ गाइड वैल्यू और 60/30 टाइल्ड बकेटिंग रणनीति, बड़े बकेट की प्राथमिक स्थापना और बाउंडेड कुकू एविकशन के साथ
- Overflow स्लॉट को [eliasfano](https://crates.io/crates/eliasfano) द्वारा एक-दिशीय गैर-घटनशील अनुक्रम के रूप में code किया जाता है, शून्य-कॉपी उधार क्वेरी का समर्थन करता है
- Build टाइम पर डुप्लिकेट हैश का पता लगाना और इनपुट को अस्वीकार करना, सैलेंट कॉन्फ्लिक्ट से बचाव हेतु
- सिरियलाइज़ेशन फॉर्मेट में magic number और version सत्यापन शामिल है; डिकोडिंग चरण में header फील्ड, लेंथ बाउंड्री और रीमैप वैल्यू डोमेन का कठोर सत्यापन किया जाता है
- `PtrMphRef` से सिरियलाइज़्ड बाइट्स को सीधे उधार लेना, अतिरिक्त मेमोरी आवंटन और alignment आवश्यकता के बिना
- शुद्ध सुरक्षित Rust implementation, शून्य `unsafe`

## उपयोग प्रदर्शन

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // स्थिर स्ट्रिंग कुंजी समुच्चय के आधार पर न्यूनतम परिपूर्ण हैश टेबल का निर्माण।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // प्रत्येक कुंजी का 0..len सीमा के भीतर स्लॉट तक यथामार्ग मैपिंग का सत्यापन।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD बैच मिक्स के ज़रिए इंडेक्स क्वेरी।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // सीधे सिरियलाइज़्ड बाइट्स से शून्य-कॉपी व्यू का निर्माण।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## इंटरफ़ेस विवरण

- `PtrMph`: निचले स्तर के स्टोरेज वाली न्यूनतम परिपूर्ण हैश टेबल, जो `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` प्रदान करती है
- `PtrMphRef`：सीरियलाइज़्ड बाइट्स या `PtrMph` पर आधारित ज़ीरो-कॉपी रीड-ओनली व्यू, जो `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` प्रदान करता है
- `Error`：बिल्डिंग और डिकोडिंग में विफलता पर लौटाया जाने वाला एरर एनम, जो `Display` और `core::error::Error` को इम्प्लीमेंट करता है
