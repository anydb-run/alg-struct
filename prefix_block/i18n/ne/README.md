# prefix_block

निश्चित पुनरारम्भ बिन्दु उपसर्ग-वृद्धिक्रमबद्ध ब्लक कोडिक लाइब्रेरी; `no_std` र जीरो-कपी बोरोइड भ्यु समर्थित।

[eliasfano](https://crates.io/crates/eliasfano) प्रयोग गरी पुनरारम्भ बिन्दुहरूको बाइट अफसेट सङ्कुचित रूपमा इन्डेक्स गर्छ, [fearless_simd](https://crates.io/crates/fearless_simd) प्रयोग गरी छेउका कुञ्जीबीच साझा उपसर्गको लम्बाइ भेक्टराइज गरी गणना गर्छ; SST डेटा ब्लक र सङ्कुचित अब्जेक्ट मेटाडेटा ब्लकका लागि उपयुक्त।

${ ./bench.md }

## विशेषताहरू

- लेखिने कुञ्जीहरू बाइट क्रमअनुसार कडाइपूर्वक बढ्दा हुनुपर्छ; दोहोरिएका वा क्रमबाहिरका कुञ्जी अस्वीकार गरिन्छन्।
- पुनरारम्भ अन्तरालअनुसार पूर्ण कुञ्जी र उपसर्ग-वृद्धि प्रत्यय भण्डारण गर्छ, परिवर्तनशील-लम्बाइ पूर्णाङ्क एन्कोडिङसँग मिलाएर दोहोरिएका उपसर्गको ओभरहेड घटाउँछ।
- पुनरारम्भ बिन्दुहरूको बाइट अफसेट Elias-Fano एन्कोडिङले एन्कोड गर्छ; डिकोडिङ पक्ष जीरो-कपी भ्युमार्फत द्विआधारी खोजद्वारा स्थान निर्धारण गर्छ।
- अन्त्यमा म्याजिक नम्बर, संस्करण, आरक्षित फ्ल्याग र लम्बाइ सत्यापन समावेश छ; काटिएका, बिग्रिएका वा अवैध लेआउट इनपुटमा क्र्यास नभई त्रुटि फिर्ता हुन्छ।
- `get` ले हिप एलोकेसनबिना खोजी गरी बोरोइड भ्यालु स्लाइस फिर्ता गर्छ, दुवै दिशाको कर्सर प्रदान गरी क्रमबद्ध र उल्टो दिशामा भ्रमण समर्थन गर्छ।
- पूर्णतः सुरक्षित Rust कार्यान्वयन, कुनै `unsafe` छैन।

## प्रयोग प्रदर्शन

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // बाइट क्रमअनुसार कडाइपूर्वक बढ्दा बहु-टेनेन्ट अब्जेक्ट कुञ्जी लेख्नुहोस्।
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

  // जीरो-कपी सत्यापन गरी पोइन्ट लुकअप निष्पादन गर्नुहोस्।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // लक्ष्यभन्दा ठूलो वा बराबर पहिलो कुञ्जी खोज्नुहोस् र त्यसपछि पछाडि दिशामा भ्रमण गर्नुहोस्।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## इन्टरफेस विवरण

- `DEFAULT_RESTART_INTERVAL`: डिफल्ट पुनरारम्भ बिन्दु अन्तराल स्थिराङ्क।
- `BlockBuilder`: ब्लक निर्माता; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` प्रदान गर्छ।
- `BlockRef`: सिरियलाइज्ड बाइटमा आधारित जीरो-कपी केवल-पढ्ने भ्यु; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` प्रदान गर्छ।
- `Cursor`: दुवै दिशाको कर्सर; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` प्रदान गर्छ।
- `common_prefix_len`: भेक्टर निर्देशका आधारमा दुई बाइट स्लाइसबीचको सबैभन्दा लामो साझा उपसर्गको लम्बाइ गणना गर्छ।
- `Error`: निर्माण र सत्यापन विफल हुँदा फिर्ता गरिने त्रुटि एन्युमेरेसन; `Display` र `core::error::Error` कार्यान्वयन गर्छ।
