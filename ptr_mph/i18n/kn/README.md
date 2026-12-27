# ptr_mph

ಸ್ಥಿರ ಏಕೈಕ ಕೀ ಸಮೂಹಗಳಿಗಾಗಿ PtrHash ಕನಿಷ್ಠ ಪರಿಪೂರ್ಣ ಹ್ಯಾಶ್ ಲೈಬ್ರರಿ; `no_std` ಮತ್ತು ಶೂನ್ಯ-ನಕಲು ಬೋರ್ ವೀಕ್ಷಣೆಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ, [eliasfano](https://crates.io/crates/eliasfano) ಬಳಸಿ ಓವರ್ಫ್ಲೋ ರೀಮ್ಯಾಪ್‌ಅನ್ನು ಸಂಕೋಚಿಸುತ್ತದೆ, [ihash](https://crates.io/crates/ihash) ಮೂಲಕ ಬೈಟ್ ಕೀ ಹ್ಯಾಶಿಂಗ್ ಒದಗಿಸುತ್ತದೆ, ಮತ್ತು [fearless_simd](https://crates.io/crates/fearless_simd) ಸಹಾಯದಿಂದ ಸಮೂಹ ಹ್ಯಾಶ್ ಮಿಶ್ರಣ ಹಾಗೂ ಗೈಡ್ ಮೌಲ್ಯ ಲೆಕ್ಕಾಚಾರವನ್ನು ವೇಗಗೊಳಿಸುತ್ತದೆ.

ನಿಘಂಟು ಸೂಚ್ಯಂಕ, ಸ್ಥಿರ ರೂಟಿಂಗ್ ಪಟ್ಟಿ, ಓದು-ಮಾತ್ರ ಕೀ-ವ್ಯಾಲ್ಯೂ ಸ್ನಾಪ್‌ಶಾಟ್ ಮುಂತಾದ ಕಡಿಮೆ ಮೆಮೊರಿ ಬಳಕೆ ಮತ್ತು ಸ್ಥಿರ-ಸಮಯದ ಸ್ಥಾನ ನಿರ್ಧಾರವನ್ನು ಗುರಿಯಿಸುವ ಸಂದರ್ಭಗಳಿಗೆ ಸೂಕ್ತ.

${ ./bench.md }

## ವೈಶಿಷ್ಟ್ಯಗಳು

- ನಿಶ್ಚಿತ-ಅಗಲದ ಗೈಡ್ ಮೌಲ್ಯಗಳು ಮತ್ತು 60/30 ಓರೆ-ಬಕೆಟ್ ತಂತ್ರವನ್ನು ಅಳವಡಿಸಲಾಗಿದೆ; ದೊಡ್ಡ ಬಕೆಟ್‌ಗಳಿಗೆ ಆದ್ಯತೆ ನೀಡಿ ಪರಿಮಿತ ಕುಕ್ಕುಟಪಕ್ಷಿ ಹೊರದಬ್ಬುವಿಕೆಯೊಂದಿಗೆ ಸಂಯೋಜಿಸಲಾಗಿದೆ
- ಓವರ್ಫ್ಲೋ ಸ್ಲಾಟ್‌ಗಳನ್ನು [eliasfano](https://crates.io/crates/eliasfano) ಮೂಲಕ ಏಕದಿಶೆ ಅಧಿಕಾ ಅನುಕ್ರಮವಾಗಿಸಿ ಎನ್‌ಕೋಡ್ ಮಾಡಲಾಗಿದೆ, ಶೂನ್ಯ-ನಕಲು ಬೋರ್ ಪ್ರಶ್ನೆಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ
- ನಿರ್ಮಾಣ ಸಮಯದಲ್ಲಿ ಪುನರಾವರ್ತಿತ ಹ್ಯಾಶ್‌ಗಳನ್ನು ಪತ್ತೆಹಚ್ಚಿ ಇನ್‌ಪುಟ್‌ಗಳನ್ನು ನಿರಾಕರಿಸಲಾಗುತ್ತದೆ, ಮೌನ ಘರ್ಷಣೆಗಳನ್ನು ತಡೆಯುತ್ತದೆ
- ಸೀರಿಯಲೈಸೇಶನ್ ಫಾರ್ಮ್ಯಾಟ್‌ನಲ್ಲಿ ಮ್ಯಾಜಿಕ್ ನಂಬರ್ ಮತ್ತು ಆವೃತ್ತಿ ಪರಿಶೀಲನೆಯಿರುತ್ತದೆ; ಡಿಕ್ಯೂಡಿಂಗ್ ಹಂತದಲ್ಲಿ ಹೆಡರ್ ಫೀಲ್ಡ್‌ಗಳು, ಉದ್ದದ ಗಡಿಗಳು ಮತ್ತು ರೀಮ್ಯಾಪ್ ಮೌಲ್ಯ ವ್ಯಾಪ್ತಿಯನ್ನು ಕಟ್ಟುನಿಟ್ಟಾಗಿ ಪರಿಶೀಲಿಸಲಾಗುತ್ತದೆ
- `PtrMphRef` ಮೂಲಕ ಸೀರಿಯಲೈಸಿಸಿದ ಬೈಟ್‌ಗಳನ್ನು ನೇರವಾಗಿ ಬೋರ್ ಮಾಡಬಹುದು; ಹೆಚ್ಚುವರಿ ಮೆಮೊರಿ ಅಲೋಕೇಶನ್ ಅಥವಾ ಅಲೈನ್‌ಮೆಂಟ್ ಅಗತ್ಯಗಳಿಲ್ಲ
- ಶುದ್ಧ ಸುರಕ್ಷಿತ Rust ಅನುಷ್ಠಾನ, ಶೂನ್ಯ `unsafe`

## ಬಳಕೆ ಪ್ರದರ್ಶನ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ಸ್ಥಿರ ಸ್ಟ್ರಿಂಗ್ ಕೀ ಸಮೂಹದ ಆಧಾರದ ಮೇಲೆ ಕನಿಷ್ಠ ಪರಿಪೂರ್ಣ ಹ್ಯಾಶ್ ಟೇಬಲ್ ನಿರ್ಮಿಸಿ.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ಪ್ರತಿ ಕೀ 0..len ವ್ಯಾಪ್ತಿಯಲ್ಲಿನ ಸ್ಲಾಟ್‌ಗೆ ಏಕೈಕವಾಗಿ ಮ್ಯಾಪ್ ಆಗಿದೆಯೇ ಎಂದು ಪರಿಶೀಲಿಸಿ.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ಸಮೂಹ ಮಿಶ್ರಣದ ಮೂಲಕ ಕ್ವೆರಿ ಸೂಚ್ಯಂಕಗಳನ್ನು ಲೆಕ್ಕಹಾಕಿ.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ಸೀರಿಯಲೈಸಿಸಿದ ಬೈಟ್‌ಗಳಿಂದ ನೇರವಾಗಿ ಶೂನ್ಯ-ನಕಲು ವೀಕ್ಷಣೆ ನಿರ್ಮಿಸಿ.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `PtrMph`: ಅಡಿಪಾಯ ಸಂಗ್ರಹಣೆಯನ್ನು ಹೊಂದಿರುವ ಕನಿಷ್ಠ ಪರಿಪೂರ್ಣ ಹ್ಯಾಶ್ ಟೇಬಲ್; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` ಒದಗಿಸುತ್ತದೆ
- `PtrMphRef`: ಸೀರಿಯಲೈಸಿಸಿದ ಬೈಟ್‌ಗಳು ಅಥವಾ `PtrMph` ಆಧಾರಿತ ಶೂನ್ಯ-ನಕಲು ಓದು-ಮಾತ್ರ ವೀಕ್ಷಣೆ; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` ಒದಗಿಸುತ್ತದೆ
- `Error`: ನಿರ್ಮಾಣ ಮತ್ತು ಡಿಕ್ಯೂಡಿಂಗ್ ವಿಫಲತೆಗಳಲ್ಲಿ ಹಿಂತಿರುಗಿಸಲಾಗುವ ದೋಷ ಎನ್ಯುಮ್; `Display` ಮತ್ತು `core::error::Error` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ
