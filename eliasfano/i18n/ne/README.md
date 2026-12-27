# eliasfano

एकदिष्ट गैर-ह्रासमान `u64` अनुक्रमहरूका लागि संकुचित Elias-Fano एन्कोडिङ/डिकोडिङ लाइब्रेरी, जसले `no_std` र शून्य-कपी बोरोइङ भ्यु समर्थन गर्छ र [fearless_simd](https://crates.io/crates/fearless_simd) मार्फत समूहगत उच्च–निम्न बिट विभाजन र पुनर्स्थापनलाई तीव्र बनाउँछ।

SST ब्लक अफसेट सूचकी, उल्टा सूची र अन्य स्थान-संवेदनशील क्रमबद्ध पूर्णाङ्क अनुक्रमका परिदृश्यहरूमा लागू।

${ ./bench.md }

## विशेषताहरू

- बिट-संकुचित निम्न-बिट सरणी र यूनरी-एन्कोडेड उच्च-बिट बिटम्यापको संयुक्त भण्डारणले स्थानलाई सूचना-सैद्धान्तिक न्यूनतम सीमाको नजिक पुर्‍याउँछ
- नियमित रूपमा नमुना लिइएको `select1` सूचकीले स्थिर-समय यादृच्छिक पठन र द्रुत उत्तरवर्ती खोज समर्थन गर्छ
- अनुक्रमण प्रारूपमा म्याजिक नम्बर र संस्करण सत्यापन समावेश छ; डिकोडिङ चरणमा लम्बाइ, प्याडिङ बिट, नमुना सूचकी, ओभरफ्लो सीमा र एकदिष्टताको कडा सत्यापन गरिन्छ
- `EliasFanoRef` ले अतिरिक्त मेमोरी विनियोजन वा संरेखण आवश्यकताबिना अनुक्रमित बाइटहरू प्रत्यक्ष बोरो गर्न दिन्छ
- शुद्ध सुरक्षित Rust कार्यान्वयन, कुनै पनि `unsafe` प्रयोगबिना

## प्रयोग प्रदर्शन

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ब्लक स्थान वा उल्टा सूचीजस्ता एकदिष्ट गैर-ह्रासमान अफसेट अनुक्रम निर्माण गर्नुहोस्।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // यादृच्छिक पठन र उत्तरवर्ती खोज।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // समूहगत यादृच्छिक पठन।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // अनुक्रमित बाइटहरूबाट सीधै शून्य-कपी भ्यु निर्माण गर्नुहोस्।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## इन्टरफेस विवरण

- `EliasFano`: आधारभूत भण्डारण भएको एन्कोडिङ/डिकोडिङ संरचना, जसले `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` र `bits_per_entry` उपलब्ध गराउँछ
- `EliasFanoRef`: अनुक्रमित बाइट वा `EliasFano` मा आधारित शून्य-कपी केवल-पठन भ्यु, जसले `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` र `max_val` उपलब्ध गराउँछ
- `Iter`: सबै मानहरूलाई क्रमशः पार गर्ने इटरेटर, जसले `Iterator` र `ExactSizeIterator` कार्यान्वयन गर्छ
- `Error`: एन्कोडिङ र सत्यापन असफल हुँदा फिर्ता गरिने त्रुटि समुच्चय, जसले `Display` र `core::error::Error` कार्यान्वयन गर्छ
