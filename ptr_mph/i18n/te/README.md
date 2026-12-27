# ptr_mph

స్థిరమైన అనన్య కీల సమితుల కోసం రూపొందించిన PtrHash కనిష్ఠ పరిపూర్ణ హ్యాషింగ్ లైబ్రరీ; `no_std` మరియు జీరో-కాపీ అప్పగీత దృక్కోణాలను మద్దతు ఇస్తుంది. ఓవర్‌ఫ్లో రీమ్యాపింగ్‌ను [eliasfano](https://crates.io/crates/eliasfano) ద్వారా సంకోచిస్తుంది, [ihash](https://crates.io/crates/ihash) ద్వారా బైట్-కీ హ్యాషింగ్‌ను అందిస్తుంది, అలాగే బల్క్ హ్యాష్ మిశ్రమణ మరియు గైడ్ విలువల గణనను [fearless_simd](https://crates.io/crates/fearless_simd) సహాయంతో వేగవంతం చేస్తుంది.

లేక్షణిక సూచికలు, స్థిరమైన రూటింగ్ టేబుల్‌లు, చదవడానికి మాత్రమే అనుమతించే కీ-వాల్యూ స్నాప్‌షాట్‌లు వంటి తక్కువ మెమరీ వినియోగం మరియు స్థిర-సమయ పోజిషనింగ్‌ను లక్ష్యంగా చేసుకున్న సందర్భాలకు అనుకూలంగా ఉంటుంది.

${ ./bench.md }

## ఫీచర్లు

- స్థిర-వెడల్పు గైడ్ విలువలు మరియు 60/30 వాలు బకెట్‌ల వ్యూహాన్ని ఉపయోగిస్తుంది; పెద్ద బకెట్‌లను ముందుగా అమర్చి, పరిమిత కుక్కూల్‌బర్డ్ ఎజెక్షన్‌తో కలిపి ఉపయోగిస్తుంది.
- ఓవర్‌ఫ్లో స్లాట్‌లను [eliasfano](https://crates.io/crates/eliasfano) ద్వారా ఏకదిశలో తగ్గని క్రమంగా ఎన్‌కోడ్ చేసి, జీరో-కాపీ అప్పగీత ప్రశ్నలను మద్దతు ఇస్తుంది.
- నిర్మాణ సమయంలో పునరావృత హ్యాషింగ్‌ను గుర్తించి ఇన్‌పుట్‌ను తిరస్కరిస్తుంది; నిశ్శబ్దంగా ఢీకొనే పరిస్థితులు ఏర్పడకుండా చేస్తుంది.
- సీరియలైజేషన్ ఫార్మాట్‌లో మ్యాజిక్ నంబర్ మరియు వెర్షన్ ధృవీకరణ ఉంటాయి; డీకోడింగ్ దశలో హెడర్ ఫీల్డ్‌లు, పొడవు హద్దులు మరియు రీమ్యాప్ విలువల పరిధులను కఠినంగా ధృవీకరిస్తుంది.
- `PtrMphRef` ద్వారా సీరియలైజ్ చేసిన బైట్‌లను నేరుగా అప్పగీత చేసుకోవచ్చు; అదనపు మెమరీ కేటాయింపు లేదా అలైన్‌మెంట్ అవసరాలు లేవు.
- పూర్తిగా సురక్షితమైన Rust అమలు; ఏ `unsafe` కూడా లేదు.

## ఉపయోగ ఉదాహరణ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // స్థిరమైన స్ట్రింగ్ కీల సమితి ఆధారంగా కనిష్ఠ పరిపూర్ణ హ్యాష్ టేబుల్‌ను నిర్మించండి.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ప్రతి కీ 0..len పరిధిలోని స్లాట్‌కు అనన్యంగా మ్యాప్ అవుతుందని ధృవీకరించండి.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ఉపయోగించి బల్క్ మిశ్రమిత క్వెరీ ఇండెక్స్‌లను గణించండి.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // సీరియలైజ్ చేసిన బైట్‌ల నుంచి నేరుగా జీరో-కాపీ దృక్కోణాన్ని నిర్మించండి.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ఇంటర్‌ఫేస్ వివరణ

- `PtrMph`: అడుగుస్థాయి నిల్వను కలిగిన కనిష్ఠ పరిపూర్ణ హ్యాష్ టేబుల్; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` విధులను అందిస్తుంది.
- `PtrMphRef`: సీరియలైజ్ చేసిన బైట్‌లు లేదా `PtrMph` ఆధారిత జీరో-కాపీ చదవడానికి మాత్రమే అనుమతించే దృక్కోణం; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` విధులను అందిస్తుంది.
- `Error`: నిర్మాణం మరియు డీకోడింగ్ విఫలమైనప్పుడు తిరిగిచేసే ఎర్రర్ ఎన్యుమరేషన్; `Display` మరియు `core::error::Error` అమలు చేస్తుంది.
