# prefix_block

निश्चित पुनरारंभ-बिंदू उपसर्ग-वृद्धि क्रमबद्ध ब्लॉक एन्कोड-डिकोड लायब्ररी, `no_std` आणि शून्य-कॉपी बॉरोएड व्यू समर्थित.

[eliasfano](https://crates.io/crates/eliasfano) वापरून पुनरारंभ-बिंदू बाइट ऑफसेटचे कॉम्पॅक्ट इंडेक्सिंग, [fearless_simd](https://crates.io/crates/fearless_simd) वापरून शेजारच्या कींच्या सामायिक उपसर्गाची लांबी व्हेक्टरीज्ड कॉम्प्युटेशन, SST डेटा ब्लॉक आणि कॉम्पॅक्ट ऑब्जेक्ट मेटाडेटा ब्लॉकसाठी योग्य.

${ ./bench.md }

## वैशिष्ट्ये

- लिहिलेल्या कीज बाइट-क्रमाने कठोरपणे वाढत्या असणे अनिवार्य; दुपटा किंवा गैरक्रमाच्या की नाकारल्या जातात
- पुनरारंभ अंतरानुसार पूर्ण की आणि उपसर्ग-वृद्धि सफिक्स संग्रहित, व्हेरिएबल-लेंथ इंटिजर एन्कोडिंगने दुपटी उपसर्ग खर्च कमी
- Elias-Fano एन्कोडिंगने पुनरारंभ-बिंदू बाइट ऑफसेट, डिकोडिंग साइड शून्य-कॉपी व्यूद्वारे बाइनरी सर्च लोकेशन
- शेवटी मॅजिक नंबर, आवृत्ती, रिझर्व्ह फ्लॅग आणि लांबी तपासणी; कापलेले, खराब किंवा अवैध लेआउट इनपुटला त्रुटी परत करते, क्रॅश होत नाही
- `get` हीप अलॉकेशनविना लुकअप करून बॉरोएड व्हॅल्यू स्लाइस परत करते, द्विदिश कर्सरने क्रमबद्ध आणि उलट ट्रव्हर्सल समर्थन
- शुद्ध सुरक्षित Rust अंमलबजावणी, शून्य `unsafe`

## वापराचे प्रादर्शन

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // बाइट-क्रमाने कठोरपणे वाढत्या मल्टीटेनंट ऑब्जेक्ट की लिहा.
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

  // शून्य-कॉपी व्हेरिफिकेशन करून पॉइंट लुकअप चालवा.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // लक्ष्यापेक्षा किंवा समान पहिल्या कीवर पोहोचून पुढे ट्रव्हर्स करा.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## इंटरफेस स्पष्टीकरण

- `DEFAULT_RESTART_INTERVAL`: डिफॉल्ट पुनरारंभ-बिंदू अंतर स्थिरांक
- `BlockBuilder`: ब्लॉक बिल्डर, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` देते
- `BlockRef`: सीरियलाइझ्ड बाइट्सवरील शून्य-कॉपी रीड-ओनली व्यू, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` देते
- `Cursor`: द्विदिश कर्सर, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` देते
- `common_prefix_len`: व्हेक्टर инструкशन्सद्वारे दोन बाइट स्लाइसमधील सर्वात लांब सामायिक उपसर्ग लांबी गणना
- `Error`: बिल्ड आणि व्हेरिफिकेशन अयशस्री झाल्यास परत जाणारी त्रुटी एनम, `Display` आणि `core::error::Error` अंमलबजावणी करते
