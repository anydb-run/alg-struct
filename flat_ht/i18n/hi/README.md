# flat_ht

डेटाबेस हैश जॉइन, हैश एग्रीगेशन और डुप्लिकेट-रिमूवल ऑपरेटरों के लिए वेक्टर-प्रोब फ्लैट हैश टेबल लाइब्रेरी, जो पूर्णतः सुरक्षित Rust कार्यान्वयन है और `no_std` का समर्थन करती है। [fearless_simd](https://crates.io/crates/fearless_simd) से एक बार में 16 कंट्रोल बाइट्स का समानांतर मिलान किया जाता है, और 7-बिट फिंगरप्रिंट तथा 87.5% अधिकतम लोड फ़ैक्टर के संयोजन से कैश-हिट घनत्व में सुधार होता है।

## विशेषताएँ

- 16-स्लॉट वेक्टर कंट्रोल ग्रुप: `match_byte` कंट्रोल बाइट्स की समानांतर फ़िल्टरिंग करता है, एक कैश-लाइन रीड से अधिकांश अमान्य प्रोब हटा दिए जाते हैं
- `FlatMultiMap`: अंतर्निहित इनलाइन रो-लिंक्ड लिस्ट, अलग-अलग हैश स्लॉट के अनुसार लोड का हिसाब रखता है; दोहराए गए की की वजह से हुआ स्क्यू बेमतलब विस्तार नहीं करता, 32-बिट इंडेक्स सीमा पार होने पर स्पष्ट त्रुटि लौटाता है
- `FlatGroupTable`: हैश एग्रीगेशन और डुप्लिकेट-रिमूवल के लिए लगातार सघन ग्रुप नंबर आवंटित करता है; की डेटा बाहरी कॉलमार या मेमोरी-पूल बफ़र में बिना कॉपी के रहती है
- शून्य `unsafe` कार्यान्वयन, `no_std` के साथ `alloc` का समर्थन

## उपयोग प्रदर्शन

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // हैश जॉइन के बिल्ड साइड मल्टी-वैल्यू मैपिंग, जो दोहराए हुए की और null-वैल्यू रो का समर्थन करती है।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // हैश एग्रीगेशन और डुप्लिकेट-रिमूवल के लिए लगातार ग्रुप-नंबर टेबल।
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## इंटरफ़ेस विवरण

- `FlatMultiMap` और `ChainIter`: मल्टी-वैल्यू रो-लिंक्ड-लिस्ट हैश टेबल और चेन-आधारित इटरटर; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` प्रदान करता है
- `FlatGroupTable`: सघन ग्रुप-नंबर हैश टेबल; `find`, `find_or_insert`, `clear` प्रदान करता है
- `match_byte`: 16-बाइट कंट्रोल ग्रुप वेक्टर मैचिंग फ़ंक्शन
- `Error`: इंडेक्स सीमा-पार त्रुटि एनम
