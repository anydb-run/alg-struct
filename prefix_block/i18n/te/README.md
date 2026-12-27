# prefix_block

నిర్ణీత రీస్టార్ట్ పాయింట్‌ల ప్రీఫిక్స్ ఇన్‌క్రిమెంట్‌లను క్రమబద్ధంగా ఎన్‌కోడ్/డీకోడ్ చేసే లైబ్రరీ; `no_std` మరియు జీరో-కాపీ బోరోయింగ్ వ్యూలను మద్దతు ఇస్తుంది.

[eliasfano](https://crates.io/crates/eliasfano)ను ఉపయోగించి రీస్టార్ట్ పాయింట్ బైట్ ఆఫ్‌సెట్‌లను కాంపాక్ట్‌గా ఇండెక్స్ చేస్తుంది; [fearless_simd](https://crates.io/crates/fearless_simd)ను ఉపయోగించి పొరుగు కీల మధ్య ఉమ్మడి ప్రీఫిక్స్ పొడవును వెక్టరైజ్ చేసి గణిస్తుంది. ఇది SST డేటా బ్లాక్‌లు మరియు కాంపాక్ట్ ఆబ్జెక్ట్ మెటాడేటా బ్లాక్‌లకు అనుకూలంగా ఉంటుంది.

${ ./bench.md }

## ఫీచర్లు

- రాసే కీలు బైట్ క్రమంలో క్రమంగా పెరగాలని కఠినంగా నిర్బంధిస్తుంది; పునరావృతం అయిన లేదా అక్రమ క్రమంలో ఉన్న కీలను తిరస్కరిస్తుంది.
- రీస్టార్ట్ అంతరాన్ని బట్టి పూర్తి కీలు, ప్రీఫిక్స్ ఇన్‌క్రిమెంట్‌లు మరియు సఫిక్స్‌లను నిల్వ చేసి, వేరియబుల్-లెంగ్త్ పూర్ణాంక ఎన్‌కోడింగ్‌తో కలిపి పునరావృత ప్రీఫిక్స్ ఖర్చును తగ్గిస్తుంది.
- రీస్టార్ట్ పాయింట్ బైట్ ఆఫ్‌సెట్‌లను Elias-Fano ఎన్‌కోడింగ్‌తో సంగ్రహిస్తుంది; డీకోడింగ్ వైపు జీరో-కాపీ వ్యూ ద్వారా బైనరీ సెర్చ్‌తో స్థానాన్ని గుర్తిస్తుంది.
- అంత్యభాగంలో మ్యాజిక్ నంబర్, వెర్షన్, రిజర్వ్ ఫ్లాగ్‌లు మరియు పొడవు ధృవీకరణను ఉంచుతుంది; కత్తిరించబడిన, దెబ్బతిన్న లేదా అక్రమ లేఅవుట్‌లోని ఇన్‌పుట్‌లు క్రాష్‌కు దారితీయకుండా తప్పును తిరిగిస్తుంది.
- `get` హీప్ అలోకేషన్ లేకుండా వెతకి, బోరోయింగ్ వ్యూ స్లైస్‌ను తిరిగిస్తుంది; క్రమబద్ధ మరియు విలోమ ట్రావర్సల్‌లకు మద్దతు ఇచ్చే ద్విదిశాత్మక కర్సర్‌ను కూడా అందిస్తుంది.
- పూర్తిగా సురక్షితమైన Rust అమలు; ఏ `unsafe` కూడా లేదు.

## ఉపయోగ ఉదాహరణ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // బైట్ క్రమంలో కఠినంగా పెరిగే మల్టీ-టెనెంట్ ఆబ్జెక్ట్ కీలను రాస్తారు.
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

  // జీరో-కాపీ ధృవీకరణ చేసి పాయింట్ సెర్చ్‌ను నిర్వహిస్తారు.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // లక్ష్యానికి సమానంగా లేదా దానికంటే ఎక్కువగా ఉన్న మొదటి కీని గుర్తించి, ఆ తర్వాత కీల వైపు ట్రావర్స్ చేస్తారు.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ఇంటర్‌ఫేస్ వివరణ

- `DEFAULT_RESTART_INTERVAL`: డీఫాల్ట్ రీస్టార్ట్ పాయింట్ అంతరం స్థిరాంకం.
- `BlockBuilder`: బ్లాక్ నిర్మాణకర్త; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` విధులను అందిస్తుంది.
- `BlockRef`: సీరియలైజ్ చేసిన బైట్‌లపై ఆధారపడిన జీరో-కాపీ రీడ్-ఒన్లీ వ్యూ; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` విధులను అందిస్తుంది.
- `Cursor`: ద్విదిశాత్మక కర్సర్; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` విధులను అందిస్తుంది.
- `common_prefix_len`: వెక్టర్ నిర్దేశాల ఆధారంగా రెండు బైట్ స్లైస్‌ల మధ్య అత్యధిక ఉమ్మడి ప్రీఫిక్స్ పొడవును గణిస్తుంది.
- `Error`: నిర్మాణం మరియు ధృవీకరణలో విఫలమైనప్పుడు తిరిగిచేయబడే ఎర్రర్ ఎన్యుమరేషన్; `Display` మరియు `core::error::Error`ను అమలు చేస్తుంది.
