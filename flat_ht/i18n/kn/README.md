# flat_ht

ಡೇಟಾಬೇಸ್‌ಗಳ ಹ್ಯಾಶ್ ಜಾಯಿಂಟ್, ಹ್ಯಾಶ್ ಅಗ್ರಿಗೇಷನ್ ಮತ್ತು ಡ್ಯೂಪ್-ರಿಮೂವ್ ಆಪರೇಟರ್‌ಗಳಿಗಾಗಿ ವೆಕ್ಟರ್-ಡಿಟೆಕ್ಷನ್ ಫ್ಲಾಟ್ ಹ್ಯಾಶ್ ಟೇಬಲ್ ಲೈಬ್ರರಿ; ಪೂರ್ಣ ಸುರಕ್ಷಿತ Rust ಅನುಷ್ಠಾನವಾಗಿದ್ದು `no_std` ಅನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ. [fearless_simd](https://crates.io/crates/fearless_simd) ನೆರವಿನಿಂದ ಒಮ್ಮೆಯಲ್ಲಿ 16 ನಿಯಂತ್ರಣ ಬೈಟ್‌ಗಳನ್ನು ಸಮಾನಾಂತರವಾಗಿ ಹೊಂದಿಸಿ, 7-ಬಿಟ್ ಫಿಂಗರ್‌ಪ್ರಿಂಟ್ ಮತ್ತು 87.5% ಗರಿಷ್ಠ ಲೋಡ್ ಫ್ಯಾಕ್ಟರ್‌ಗಳೊಂದಿಗೆ ಕ್ಯಾಶ್-ಹಿಟ್ ಸಾಂದ್ರತೆಯನ್ನು ಹೆಚ್ಚಿಸುತ್ತದೆ.

## ವೈಶಿಷ್ಟ್ಯಗಳು

- 16-ಸ್ಲಾಟ್ ವೆಕ್ಟರ್ ನಿಯಂತ್ರಣ ಗುಂಪು: `match_byte` ನಿಯಂತ್ರಣ ಬೈಟ್‌ಗಳನ್ನು ಸಮಾನಾಂತರವಾಗಿ ಫಿಲ್ಟರ್ ಮಾಡುತ್ತದೆ; ಒಂದೇ ಕ್ಯಾಶ್ ಲೈನ್ ಓದಿನಲ್ಲಿ ಅಮಾನ್ಯ ಡಿಟೆಕ್ಷನ್‌ಗಳ ಬಹುಪಾಲನ್ನು ತೆಗೆದುಹಾಕಬಹುದು
- `FlatMultiMap`: ಒಳಗೊಂಡಿರುವ ಎಂಬೆಡ್ಡ್ ರೋ-ಲಿಂಕ್‌ಡ್ ಲಿಸ್ಟ್ ಹೊಂದಿದ್ದು, ವಿಭಿನ್ನ ಹ್ಯಾಶ್ ಸ್ಲಾಟ್‌ಗಳ ಲೋಡ್‌ವಾರು ಅಂಕಿಅಂಶಗಳನ್ನು ಸಂಗ್ರಹಿಸುತ್ತದೆ; ಪುನರಾವರ್ತಿತ ಕೀಗಳ ಷೇಡಿಂಗ್ ಅರ್ಥವಿಲ್ಲದ ವಿಸ್ತರಣೆಗೆ ಕಾರಣವಾಗುವುದಿಲ್ಲ, 32-ಬಿಟ್ ಸೂಚ್ಯಂಕ ಮಿತಿ ದಾಟಿದರೆ ಸ್ಪಷ್ಟ ದೋಷವನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ
- `FlatGroupTable`: ಹ್ಯಾಶ್ ಅಗ್ರಿಗೇಷನ್ ಮತ್ತು ಡ್ಯೂಪ್-ರಿಮೂವ್‌ಗಾಗಿ ಸತತವಾದ ಸಾಂದ್ರ ಗುಂಪು ಸಂಖ್ಯೆಗಳನ್ನು ಹಂಚಿಕೆ ಮಾಡುತ್ತದೆ; ಕೀ-ಡೇಟಾವನ್ನು ಹೊರಗಿನ ಕಾಲಮ್-ಆಧಾರಿತ ಅಥವಾ ಮೆಮೊರಿ-ಪೂಲ್ ಬಫರ್‌ಗಳಲ್ಲಿ ಇರಲಿಟ್ಟು ನಕಲಿಸುವ ಅಗತ್ಯವಿಲ್ಲ
- ಶೂನ್ಯ `unsafe` ಅನುಷ್ಠಾನ, `no_std` ಜೊತೆಗೆ `alloc` ಅನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ

## ಬಳಕೆ ಪ್ರದರ್ಶನ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ಹ್ಯಾಶ್ ಜಾಯಿಂಟ್ ನಿರ್ಮಾಣ ಭಾಗದ ಬಹು-ಮೌಲ್ಯದ ಮ್ಯಾಪಿಂಗ್; ಪುನರಾವರ್ತಿತ ಕೀಗಳು ಮತ್ತು ಖಾಲಿ-ರೋಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ಹ್ಯಾಶ್ ಅಗ್ರಿಗೇಷನ್ ಮತ್ತು ಡ್ಯೂಪ್-ರಿಮೂವ್‌ಗಾಗಿ ಸತತ ಗುಂಪು-ಸಂಖ್ಯಾ ಟೇಬಲ್.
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

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `FlatMultiMap` ಮತ್ತು `ChainIter`: ಬಹು-ಮೌಲ್ಯದ ರೋ-ಲಿಂಕ್‌ಡ್ ಲಿಸ್ಟ್ ಹ್ಯಾಶ್ ಟೇಬಲ್ ಮತ್ತು ಚೈನ್ ಇಟರೇಟರ್; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` ಒದಗಿಸುತ್ತವೆ
- `FlatGroupTable`: ಸಾಂದ್ರ ಗುಂಪು-ಸಂಖ್ಯಾ ಹ್ಯಾಶ್ ಟೇಬಲ್; `find`, `find_or_insert`, `clear` ಒದಗಿಸುತ್ತದೆ
- `match_byte`: 16-ಬೈಟ್ ನಿಯಂತ್ರಣ-ಗುಂಪು ವೆಕ್ಟರ್ ಹೊಂದಿಸುವ ಫಂಕ್ಷನ್
- `Error`: ಸೂಚ್ಯಂಕ ಮಿತಿ ದಾಟಿದ ದೋಷ ಎನ್ಯುಮ್
