# ptr_mph

स्थिर एकमात्र कि सेटका लागि PtrHash न्यूनतम पूर्ण हैस लाइब्रेरी, `no_std` र शून्य-क्यापि बुर्जो भ्यू समर्थन गर्छ, [eliasfano](https://crates.io/crates/eliasfano) मार्फत ओभरफ्लो रिम्यापिङ सङ्कुचन गर्छ, [ihash](https://crates.io/crates/ihash) मार्फत बाइट कि हैसिङ प्रदान गर्छ, र [fearless_simd](https://crates.io/crates/fearless_simd) को सहायताले थुप्रो हैस मिक्स र ग्युडिङ भ्याल्यू गणना त्वरित गर्छ।

शब्दकोश इन्डेक्स, स्थिर राउटिङ टेबल, केवल-पठन कि-भ्याल्यू स्न्यापसट जस्ता कम मेमोरी खपत र स्थिर समय अवस्थितीकरण आवश्यक पर्ने परिस्थितिहरूमा उपयुक्त।

${ ./bench.md }

## विशेषताहरू

- निश्चित चौडाइ ग्युडिङ भ्याल्यू र 60/30 ढिलाई बकेटिङ नीति अपनाउने, ठूला बकेट प्राथमिकतापूर्वक राखिने र सीमित क्वीक एक्सपुल्सनसँग जोडिएको
- ओभरफ्लो स्लटहरू [eliasfano](https://crates.io/crates/eliasfano) मार्फत एकादिशील गैर-घट्ने अनुक्रममा कोड गरिन्छ, शून्य-क्यापि बुर्जो खोज समर्थन गर्छ
- बिल्ड समयमा दोहोरिने हैस पहिचान गरी इनपुट अस्वीकार गर्छ, मौन ठकरा टाल्छ
- क्रमिकीकरण रूपमा जादुई सङ्ख्या र संस्करण सत्यापन समावेश छ, डिकोडिङ चरणमा हेडर फील्ड, लम्बाइ सीमा र रिम्यापिङ मान क्षेत्रको कठोर सत्यापन गर्छ
- `PtrMphRef` ले क्रमिकीकृत बाइटहरू सिधै बुर्जो गर्छ, थप मेमोरी असाइनमेन्ट र एलाइनमेन्ट आवश्यकता छैन
- पूर्ण सुरक्षित Rust कार्यान्वयन, शून्य `unsafe`

## प्रयोग उदाहरण

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // स्थिर स्ट्रिङ कि सेटबाट न्यूनतम पूर्ण हैस टेबल बनाउनुहोस्।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // प्रत्येक कि 0..len भित्रको स्लटमा एकमात्र म्यापिङ भएको पुष्टि गर्नुहोस्।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD थुप्रो मिक्स खोज इन्डेक्स प्रयोग गर्नुहोस्।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // क्रमिकीकृत बाइटबाट सिधै शून्य-क्यापि भ्यू बनाउनुहोस्।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## इन्टरफेस विवरण

- `PtrMph`: आधारभूत भण्डारण भएको न्यूनतम पूर्ण हैस टेबल, `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` प्रदान गर्छ।
- `PtrMphRef`: क्रमिकीकृत बाइट वा `PtrMph` आधारित शून्य-क्यापि केवल-पठन भ्यू, `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` प्रदान गर्छ।
- `Error`: बिल्ड र डिकोडिङ असफल हुँदा फर्किने त्रुटि एनम्, `Display` र `core::error::Error` कार्यान्वयन गर्छ।
