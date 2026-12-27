# flat_ht

డేటాబేస్ హ్యాష్ జాయిన్‌లు, హ్యాష్ అగ్రిగేషన్‌లు మరియు డ్యూప్‌లైకేషన్ రిమూవల్ ఆపరేటర్ల కోసం వెక్టర్-ఆధారిత డిటెక్షన్‌కు అనుకూలమైన ఫ్లాట్ హ్యాష్ టేబుల్ లైబ్రరీ; పూర్తిగా సురక్షితమైన Rust అమలు, `no_std` మద్దతు. [fearless_simd](https://crates.io/crates/fearless_simd) ద్వారా ఒకేసారి 16 కంట్రోల్ బైట్‌లను సమాంతరంగా పోల్చి, 7-బిట్ ఫింగర్‌ప్రింట్‌తో 87.5% గరిష్ఠ లోడ్ ఫ్యాక్టర్‌ను కలిపి క్యాష్ హిట్ సాంద్రతను పెంచుతుంది.

## ఫీచర్లు

- 16-స్లాట్ వెక్టర్ కంట్రోల్ గ్రూప్: `match_byte` కంట్రోల్ బైట్లను పార్లల్‌గా ఫిల్టర్ చేసి, ఒకే క్యాష్ లైన్ రీడ్‌తో అచేతన ప్రోబ్‌లలో మహాభాగాన్ని తొలగిస్తుంది
- `FlatMultiMap`: ఇంట్లోనే ఎంబెడెడ్ రో-లింక్డ్ లిస్ట్, వేర్వేరు హ్యాష్ స్లాట్ల ప్రకారం లోడ్‌ను గణిస్తుంది; పునరావృత కీల షీల్డ్ వల్ల అనవసరమైన విస్తరణ జరగదు, 32-బిట్ ఇండెక్స్ పరిమితిని దాటితే స్పష్టమైన ఎర్రర్‌ను తిరిగి ఇస్తుంది
- `FlatGroupTable`: హ్యాష్ అగ్రిగేషన్ మరియు డిడియూప్లికేషన్‌కు వరుసగా సాంద్రమైన గ్రూప్ నంబర్లను కేటాయిస్తుంది; కీ డేటా బాహ్య కాలమ్-ఆరిటెడ్ లేదా మెమరీ పూల్ బఫర్‌లోనే ఉండి కాపీ అవ్వనవసరం లేదు
- `unsafe` కోడ్ అయినా లేని అమలు; `no_std` తో పాటు `alloc` మద్దతు

## ఉపయోగ డెమో

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // హ్యాష్ జాయిన్ బిల్డ్ సైడ్‌కు మల్టీ-వాల్యూ మ్యాప్; పునరావృత కీలు మరియు null రోలను మద్దతు ఇస్తుంది.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // హ్యాష్ అగ్రిగేషన్ మరియు డిడియూప్లికేషన్ కోసం వరుస సాంద్రమైన గ్రూప్ నంబర్ టేబుల్.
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

## ఇంటర్ఫేస్ వివరణ

- `FlatMultiMap` మరియు `ChainIter`: మల్టీ-వాల్యూ రో-లింక్డ్ లిస్ట్ హ్యాష్ టేబుల్ మరియు చైన్ ఇటరేటర్; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` అందిస్తుంది
- `FlatGroupTable`: సాంద్రమైన గ్రూప్ నంబర్ హ్యాష్ టేబుల్; `find`, `find_or_insert`, `clear` అందిస్తుంది
- `match_byte`: 16-బైట్ కంట్రోల్ గ్రూప్ వెక్టర్ మ్యాచ్ ఫంక్షన్
- `Error`: ఇండెక్స్ పరిమితి దాటిన ఎర్రర్ ఎన్యూమ్
