# prefix_block

नियतात्मक रीस्टार्ट-पॉइंट प्रीफ़िक्स-इंक्रीमेंटल ऑर्डर्ड ब्लॉक एन्कोडिंग-डिकोडिंग लाइब्रेरी, जो `no_std` और ज़ीरो-कॉपी लॉन्-व्यू का समर्थन करती है।

[eliasfano](https://crates.io/crates/eliasfano) का उपयोग कर रीस्टार्ट-पॉइंट बाइट ऑफ़सेट की सघन इंडेक्सिंग करती है, [fearless_simd](https://crates.io/crates/fearless_simd) का उपयोग कर पड़ोसी कीज़ की साझा प्रीफ़िक्स लंबाई की वेक्टराइज़्ड गणना करती है; SST डेटा ब्लॉक और सघन ऑब्जेक्ट मेटाडेटा ब्लॉक के लिए उपयुक्त।

${ ./bench.md }

## विशेषताएँ

- लिखी जाने वाली कीज़ का बाइट-क्रम में कड़ाई से बढ़ता क्रम अनिवार्य है; डुप्लिकेट या बे-क्रम कीज़ का निषेध
- रीस्टार्ट अंतराल के अनुसार पूर्ण की और प्रीफ़िक्स-इंक्रीमेंटल सफ़िक्स संग्रह करती है; दोहराए प्रीफ़िक्स की लागत घटाने हेतु वेरिएबल-लेंथ इंटीजर एन्कोडिंग के साथ जोड़ा गया है
- रीस्टार्ट-पॉइंट बाइट ऑफ़सेट को एलियास-फ़ानो एन्कोडिंग से एन्कोड करती है; डिकोडर पक्ष ज़ीरो-कॉपी व्यू के ज़रिए बाइनरी सर्च द्वारा स्थान-निर्धारण करता है
- अंत में मैजिक नंबर, वर्ज़न, रिज़र्व्ड फ़्लैग और लंबाई जाँच शामिल है; कटी हुई, क्षतिग्रस्त या अवैध लेआउट इनपुट पर क्रैश बिना त्रुटि लौटाता है
- `get` बिना हीप-अलॉकेशन की खोज करता है और लोन की गई वैल्यू स्लाइस लौटाता है; क्रमिक और उलट-क्रम ट्रैवर्सल हेतु द्विदिशीय कर्सर उपलब्ध कराता है
- शुद्ध सेफ़ Rust कार्यान्वयन, शून्य `unsafe`

## उपयोग-प्रदर्शन

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // बाइट-क्रम में कड़ाई से बढ़ती मल्टी-टेनेंट ऑब्जेक्ट कीज़ लिखें।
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

  // ज़ीरो-कॉपी सत्यापन करें और पॉइंट-लुकअप चलाएँ।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // लक्ष्य से बड़ी या बराबर पहली की पर जाएँ और आगे की ओर ट्रैवर्स करें।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## इंटरफ़ेस विवरण

- `DEFAULT_RESTART_INTERVAL`: डिफ़ॉल्ट रीस्टार्ट-पॉइंट अंतराल स्थिरांक
- `BlockBuilder`: ब्लॉक बिल्डर; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` उपलब्ध कराता है
- `BlockRef`: सीरीलाइज़्ड बाइट्स पर आधारित ज़ीरो-कॉपी रीड-ओनली व्यू; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` उपलब्ध कराता है
- `Cursor`: द्विदिशीय कर्सर; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` उपलब्ध कराता है
- `common_prefix_len`: वेक्टर निर्देशों के आधार पर दो बाइट स्लाइस की लंबतम साझा प्रीफ़िक्स लंबाई की गणना करता है
- `Error`: निर्माण और सत्यापन विफलता पर लौटाई जाने वाली त्रुटि एनम; `Display` और `core::error::Error` लागू करता है
