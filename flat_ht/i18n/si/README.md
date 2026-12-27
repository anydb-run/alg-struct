# flat_ht

දත්ත ගබඩා hash join, hash aggregation සහ deduplication සාධක සඳහා වූ vector probe flat hash table පුස්තකාලයක්; පිරිසැදි ආරක්ෂිත Rust ක්‍රියාත්මක කිරීම, `no_std` සහනය. [fearless_simd](https://crates.io/crates/fearless_simd) භාවිතයෙන් control bytes 16ක් එකවර parallel match කිරීම, 7-bit fingerprint සහ 87.5% ඉහළම load factor සමඟ cache hit density ඉහළ දමයි.

## විශේෂතා

- 16-slot vector control group: `match_byte` parallelව control bytes filter කරයි, cache line එකක් කියවීමෙන් invalid probe බහුතරයක් ඉවත් කරයි
- `FlatMultiMap`: embedded row linked list, වෙනස් hash slot අනුව load statistics, නැවත නැවත එන key skew අර්ථ රහිත expansion trigger නොකරයි, 32-bit index limit ඉක්මවූ විට explicit error මුදාහැරේ
- `FlatGroupTable`: hash aggregation සහ deduplication සඳහා contiguous dense group number assign කරයි, key දත්ත external columnar හෝ memory pool buffer වල රැඳී පවතී, copy අවශ්‍ය නොවේ
- `unsafe` code නොමැති implementation, `no_std` + `alloc` සහනය

## භාවිතා පෙන්වීම

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash join build-side multi-value map, නැවත නැවත එන key සහ null row සහනය.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash aggregation සහ deduplication contiguous group number table.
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

## API විස්තරය

- `FlatMultiMap` සහ `ChainIter`: multi-value row linked list hash table සහ chain iterator, `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` සපයයි
- `FlatGroupTable`: dense group number hash table, `find`, `find_or_insert`, `clear` සපයයි
- `match_byte`：16-බයිට පාලන කණ්ඩායම දෛශික ගැලපුම් ශ්‍රේණිය
- `Error`：සූචිකා සීමාව ඉක්මවීම දෝෂ ඉනාමුමේෂනය
