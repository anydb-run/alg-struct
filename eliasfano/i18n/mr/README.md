# eliasfano

एकतरफा अ-ह्रासक्रमी `u64` अनुक्रमांसाठी कॉम्पॅक्ट Elias-Fano एन्कोडिंग-डिकोडिंग लायब्ररी; `no_std` आणि शून्य-कॉपी बॉरोव्ह्ड व्ह्यूजना समर्थन देते, तसेच [fearless_simd](https://crates.io/crates/fearless_simd) वापरून बॅचमधील उच्च-निम्न बिट्सचे विभाजन आणि पुनर्स्थापन वेगवान करते.

SST ब्लॉक ऑफसेट इंडेक्स, इन्व्हर्स इंडेक्स लिस्ट यांसारख्या जागेच्या दृष्टीने संवेदनशील क्रमबद्ध पूर्णांक अनुक्रमांच्या परिस्थितीसाठी उपयुक्त.

${ ./bench.md }

## वैशिष्ट्ये

- बिट-कॉम्पॅक्ट लो-ऑर्डर अॅरे आणि युनरी-एन्कोडेड हाय-ऑर्डर बिटमॅप यांच्या संयुक्त संग्रहामुळे जागेचा वापर माहिती-सैद्धांतिक निचल्या मर्यादेच्या जवळपास राहतो.
- नियमित नमुने घेणारा `select1` इंडेक्स; स्थिर-वेळ यादृच्छिक वाचन आणि द्रुत उत्तरवर्ती क्वेरीला समर्थन देते.
- सीरियलाइझेशन फॉरमॅटमध्ये मॅजिक नंबर आणि आवृत्ती पडताळणी असते; डिकोडिंगदरम्यान लांबी, पॅडिंग बिट्स, नमुना इंडेक्स, ओव्हरफ्लो सीमा आणि एकतरफा क्रम यांची काटेकोर पडताळणी केली जाते.
- `EliasFanoRef` सीरियलाइझ्ड बाइट्स थेट बॉरो करते; अतिरिक्त मेमरी अलोकेशन किंवा अलाइनमेंटची गरज नसते.
- शुद्ध सुरक्षित Rust अंमलबजावणी; एकही `unsafe` वापरलेला नाही.

## वापराचे उदाहरण

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ब्लॉकच्या स्थानांसारखे किंवा इन्व्हर्स इंडेक्स लिस्टसारखे एकतरफा अ-ह्रासक्रमी ऑफसेट अनुक्रम तयार करा.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // यादृच्छिक वाचन आणि उत्तरवर्ती क्वेरी.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // बॅचमधील यादृच्छिक वाचन.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // सीरियलाइझ्ड बाइट्समधून थेट शून्य-कॉपी व्ह्यू तयार करा.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## इंटरफेसचे स्पष्टीकरण

- `EliasFano`: अंतर्निहित संग्रह असलेली एन्कोडिंग-डिकोडिंग संरचना; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` उपलब्ध करून देते.
- `EliasFanoRef`: सीरियलाइझ्ड बाइट्स किंवा `EliasFano` वर आधारित शून्य-कॉपी केवळ-वाचन व्ह्यू; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` उपलब्ध करून देते.
- `Iter`: सर्व मूल्यांचा क्रमाने भ्रमण करणारा इटरेटर; `Iterator` आणि `ExactSizeIterator` अंमलबजावणी करते.
- `Error`: एन्कोडिंग आणि पडताळणीमध्ये अपयश आल्यास परत केली जाणारी त्रुटी एन्युमरेशन; `Display` आणि `core::error::Error` अंमलबजावणी करते.
