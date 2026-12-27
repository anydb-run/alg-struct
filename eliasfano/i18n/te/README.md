# eliasfano

అణుక వృద్ధి క్రమానిక `u64` శ్రేణులకు సాంద్రతైన Elias-Fano ఎన్‌కోడ్/డికోడ్ లైబ్రరీ, `no_std` మరియు జెరో-కాపీ రిఫరెన్స్ వ్యూలను మద్దతిస్తుంది, [fearless_simd](https://crates.io/crates/fearless_simd) ద్వారా బ్యాచ్ హై/లో బిట్ విభజన మరియు పునర్నిర్మాణాన్ని వేగవంతం చేస్తుంది.

SST బ్లాక్ ఆఫ్‌సెట్ ఇండెక్సులు, ఇన్‌వర్స్డ్ లిస్టుల వంటి స్థలం-సంవేదనశీల క్రమానిక పూర్ణాంక శ్రేణి దృష్టాంతాలకు అనుకూలం.

${ ./bench.md }

## లక్షణాలు

- బిట్-సాంద్రతైన లో-బిట్ అరే మరియు యూనరీ ఎన్‌కోడింగ్ హై-బిట్ బిట్‌మ్యాప్ సంయోగిత నిల్వ, స్థలం సమాచార సిద్ధాంత దిగువ హద్దుకు దగ్గరగా ఉంటుంది
- నియమితంగా `select1` ఇండెక్సులను నమూనా చేసి, స్థిరాంక సమయంలో ర్యాండమ్ రీడ్ మరియు వేగవంతమైన పరవర్తన ప్రశ్నలను మద్దతిస్తుంది
- సీరియలైజేషన్ ఫార్మాట్‌లో మేజిక్ నంబర్ మరియు వర్షన్ తనిఖీ ఉంటుంది; డీకోడింగ్ దశలో పొడవు, ప్యాడింగ్ బిట్లు, నమూనా ఇండెక్సులు, ఓవర్ఫ్లో హద్దులు మరియు అణుకత్వాన్ని కఠినంగా ధృవీకరిస్తుంది
- `EliasFanoRef` ద్వారా సీరియలైజ్ చేసిన బైటులను నేరుగా రిఫర్ చేయబడుతుంది, అదనపు మెమరీ ఆలోకత మరియు ఎలైన్‌మెంట్ అవసరాలు లేవు
- పూర్తిగా సేఫ్ Rust అమలు, `unsafe` పూర్తిగా లేదు

## వాడకూ వివరణ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // అణుక వృద్ధి క్రమానిక ఆఫ్‌సెట్ శ్రేణిని నిర్మించండి, ఉదా. SST బ్లాక్ స్థానాలు లేదా ఇన్‌వర్స్డ్ లిస్టులు.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ర్యాండమ్ రీడ్ మరియు పరవర్తన ప్రశ్నలు.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // బ్యాచ్ ర్యాండమ్ రీడ్.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // సీరియలైజ్ చేసిన బైటుల నుండి నేరుగా జెరో-కాపీ వ్యూను నిర్మించండి.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ఇంటర్‌ఫేస్ వివరణ

- `EliasFano`: మూల నిల్వాన్ని కలిగిన ఎన్‌కోడ్/డికోడ్ నిర్మాణం; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` అందిస్తుంది
- `EliasFanoRef`: సీరియలైజ్ చేసిన బైటులు లేదా `EliasFano` ఆధారిత జెరో-కాపీ రీడ్-ఆన్లీ వ్యూ; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` అందిస్తుంది
- `Iter`: అన్ని విలువలను క్రమంగా పునరావృతం చేసే ఇటరేటర్, `Iterator` మరియు `ExactSizeIterator` ను అమలుచేస్తుంది
- `Error`: ఎన్‌కోడింగ్ మరియు తనిఖీ విఫలమయ్యేటప్పుడు పరవర్తించే ఎర్రర్ ఎన్‌యూమ్, `Display` మరియు `core::error::Error` ను అమలుచేస్తుంది
