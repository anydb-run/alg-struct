# flat_ht

डेटाबेस ह्यास् कनेक्सन, ह्यास् एग्रिगेसन र डुप्लिकेट हटाउने अपरेटरहरूका लागि भेक्टर-खोजी फ्ल्याट ह्यास् टेबल लाइब्रेरी, पूर्णतः सुरक्षित Rust कार्यान्वयन र `no_std` समर्थनसहित। [fearless_simd](https://crates.io/crates/fearless_simd) को सहायताले एकैपटक 16 वटा कन्ट्रोल बाइट समानान्तर रूपमा मिलाउँछ, र 7-बिट फिङ्गरप्रिन्ट तथा 87.5% अधिकतम लोड फ्याक्टरको समन्वयले क्यास मिस घनत्व बढाउँछ।

## विशेषताहरू

- 16-स्लट भेक्टर कन्ट्रोल समूह: `match_byte` ले कन्ट्रोल बाइटहरू समानान्तर रूपमा फिल्टर गर्छ, एकै क्यास लाइन पढाइमै अधिकांश अमान्य खोजीहरू हटाउन सक्छ
- `FlatMultiMap`: अन्तर्निहित इनलाइन लिङ्क्ड-लिस्टसहित, विभिन्न ह्यास् स्लटअनुसार लोडको तथ्याङ्क राख्छ; दोहोरिएका कुञ्जीहरूको झुकावले अर्थहीन विस्तार गराउँदैन, र 32-बिट इन्डेक्स सीमा नाघेमा स्पष्ट त्रुटि फर्काउँछ
- `FlatGroupTable`: ह्यास् एग्रिगेसन र डुप्लिकेट हटाउने कार्यका लागि निरन्तर र घना समूह-नम्बरहरू आवंटन गर्छ; कुञ्जी-डेटा बाहिरी कलम-आधारित वा मेमोरी-पूल बफरमै रहन्छ, प्रतिलिपि गर्नुपर्दैन
- शून्य `unsafe` कार्यान्वयन, `no_std` सँगै `alloc` समर्थन गर्छ

## प्रयोग प्रदर्शन

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ह्यास् कनेक्सनको निर्माण पक्षका लागि बहुमान म्यापिङ; दोहोरिएका कुञ्जी र खाली-मान पङ्क्तिहरू समर्थन गर्छ।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ह्यास् एग्रिगेसन र डुप्लिकेट हटाउने कार्यका लागि निरन्तर समूह-नम्बर तालिका।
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

## इन्टरफेस विवरण

- `FlatMultiMap` र `ChainIter`: बहुमान पङ्क्ति-लिङ्क्ड-लिस्ट ह्यास् टेबल तथा लिङ्क्ड इटरेटर; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` उपलब्ध गराउँछन्
- `FlatGroupTable`: घना समूह-नम्बर ह्यास् टेबल; `find`, `find_or_insert`, `clear` उपलब्ध गराउँछ
- `match_byte`: 16-बाइट कन्ट्रोल समूहको भेक्टर मिलान फलन
- `Error`: इन्डेक्स सीमा नाघेको त्रुटि एन्युमेरेसन
