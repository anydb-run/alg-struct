# eliasfano

मोनोटोनिक नॉन-डिक्रीजिंग `u64` अनुक्रमों के लिए एक कॉम्पैक्ट Elias-Fano एन्कोडिंग-डिकोडिंग लाइब्रेरी, जो `no_std` और ज़ीरो-कॉपी बॉरोइंग व्यूज़ को सपोर्ट करती है, और [fearless_simd](https://crates.io/crates/fearless_simd) के ज़रिए बैच हाई-लो बिट स्प्लिटिंग और रिस्टोरेशन को तेज़ करती है।

SST ब्लॉक ऑफ़सेट इंडेक्स, इन्वर्स इंडेक्स लिस्ट जैसे स्पेस-सेंसिटिव ऑर्डर्ड इंटीजर अनुक्रम सिनारियो के लिए उपयुक्त।

${ ./bench.md }

## फ़ीचर्स

- बिट-कॉम्पैक्ट लो-बिट ऐरे और यूनरी-एन्कोडेड हाई-बिट बिटमैप के कॉम्बिनेशन से स्टोरेज, जो स्पेस में इंफ़ॉर्मेशन-थ्योरी लोअर बाउंड के करीब है
- नियमित अंतराल पर `select1` इंडेक्स का सैंपलिंग, जो कॉन्स्टेंट-टाइम रैंडम एक्सेस और तेज़ सक्सेसर क्वेरी को सपोर्ट करता है
- सीरियलाइज़ेशन फ़ॉर्मैट में मैजिक नंबर और वर्ज़न वैलिडेशन शामिल हैं; डिकोडिंग के दौरान लेंथ, पैडिंग बिट्स, सैंपलिंग इंडेक्स, ओवरफ़्लो बाउंड्री और मोनोटोनिसिटी की सख़्त जाँच होती है
- `EliasFanoRef` सीरियलाइज़्ड बाइट्स को सीधे बॉरो करने की सुविधा देता है, जिससे अतिरिक्त मेमोरी एलोकेशन और अलाइनमेंट ज़रूरतें ख़त्म हो जाती हैं
- पूरी तरह से सेफ़ Rust इम्प्लीमेंटेशन, बिना किसी `unsafe` के

## उपयोग का उदाहरण

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ब्लॉक लोकेशन या इन्वर्स इंडेक्स लिस्ट जैसा मोनोटोनिक नॉन-डिक्रीजिंग ऑफ़सेट अनुक्रम बनाएँ।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // रैंडम एक्सेस और सक्सेसर क्वेरी करें।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // बैच रैंडम एक्सेस करें।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // सीरियलाइज़्ड बाइट्स से सीधे ज़ीरो-कॉपी व्यू बनाएँ।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## इंटरफ़ेस का विवरण

- `EliasFano`: अंडरलाइंग स्टोरेज वाला एन्कोडिंग-डिकोडिंग स्ट्रक्चर, जो `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` प्रदान करता है
- `EliasFanoRef`: सीरियलाइज़्ड बाइट्स या `EliasFano` पर आधारित ज़ीरो-कॉपी रीड-ओनली व्यू, जो `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` प्रदान करता है
- `Iter`: सभी वैल्यूज़ को क्रम से ट्रैवर्स करने वाला इटरेटर, जो `Iterator` और `ExactSizeIterator` को इम्प्लीमेंट करता है
- `Error`: एन्कोडिंग और वैलिडेशन फ़ेल होने पर लौटाया जाने वाला एरर एनम, जो `Display` और `core::error::Error` को इम्प्लीमेंट करता है
