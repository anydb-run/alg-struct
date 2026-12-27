# flat_ht

डेटाबेस हॅश जॉइन, हॅश अॅग्रिगेशन आणि डुप्लिकेट-निवारण ऑपरेटर्ससाठी व्हेक्टर-शोध प्रदान करणारी फ्लॅट हॅश टेबल लायब्ररी; ही पूर्णपणे सुरक्षित Rust अंमलबजावणी असून `no_std` समर्थन करते. [fearless_simd](https://crates.io/crates/fearless_simd) द्वारे एकाच टप्प्यात 16 कंट्रोल बाइट्सची समांतर जुळणी होते, तसेच 7-बिट फिंगरप्रिंट आणि 87.5% कमाल लोड फॅक्टर यांचा संयोग करून कॅश हिट घनता वाढते.

## वैशिष्ट्ये

- 16-स्लॉट व्हेक्टर कंट्रोल ग्रुप: `match_byte` कंट्रोल बाइट्सची समांतर फिल्टरिंग करते; एका कॅश लाइन रीडमध्ये बहुतेक अवैध शोधप्रयत्न वगळता येतात
- `FlatMultiMap`: अंतर्निहित एम्बेडेड रो-लिंक्ड लिस्ट; विविध हॅश स्लॉट्सनुसार लोडची आकडेवारी ठेवते. पुनरावृत्त कीजमुळे होणारा झुकाव अनावश्यक विस्ताराला कारणीभूत ठरत नाही, तर 32-बिट इंडेक्सची कमाल मर्यादा ओलांडल्यास स्पष्ट त्रुटी परत केली जाते
- `FlatGroupTable`: हॅश अॅग्रिगेशन आणि डुप्लिकेट-निवारणासाठी सलग, दाट ग्रुप नंबर वाटप करते; की-डेटा बाह्य कॉलम-स्टोर्ड किंवा मेमरी-पूल बफरमध्येच राहतो, त्यामुळे प्रतिकृतीकरणाची गरज भासत नाही
- शून्य `unsafe` अंमलबजावणी; `no_std` व `alloc` यांचे समर्थन

## वापराचे उदाहरण

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // हॅश जॉइनच्या बिल्ड पक्षासाठी मल्टीवॅल्यू मॅपिंग; पुनरावृत्त कीज आणि नल-वॅल्यू रोसह समर्थन.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // हॅश अॅग्रिगेशन आणि डुप्लिकेट-निवारणासाठी सलग ग्रुप-नंबर टेबल.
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

## इंटरफेस स्पष्टीकरण

- `FlatMultiMap` आणि `ChainIter`: मल्टीवॅल्यू रो-लिंक्ड लिस्ट हॅश टेबल आणि चेन-आधारित इटरेटर; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` उपलब्ध करून देतात
- `FlatGroupTable`: दाट ग्रुप-नंबर हॅश टेबल; `find`, `find_or_insert`, `clear` उपलब्ध करून देते
- `match_byte`: 16-बाइट कंट्रोल ग्रुपची व्हेक्टर-जुळणी करणारे फंक्शन
- `Error`: इंडेक्स मर्यादा ओलांडण्याची त्रुटी-एन्युमरेशन
