# eliasfano

ಏಕಮಾನವಾಗಿ ಕಡಿಮೆಯಾಗದ `u64` ಸರಣಿಗಳಿಗೆ ಸಂಕುಚಿತ Elias-Fano ಎಂಕೋಡಿಂಗ್-ಡೀಕೋಡಿಂಗ್ ಲೈಬ್ರರಿ, `no_std` ಮತ್ತು ಶೂನ್ಯ-ಕಾಪಿ ಒಡ್ಡಿಕೆ ದೃಷ್ಟಿಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ, [fearless_simd](https://crates.io/crates/fearless_simd) ಮೂಲಕ ಗುಂಪು ಉನ್ನತ-ನೀಳು ಬಿಟ್‌ಗಳ ವಿಭಜನೆ ಮತ್ತು ಪುನರ್ಸಂಯೋಜನೆಯ ವೇಗವರ್ಧನೆ ನೀಡುತ್ತದೆ.

SST ಬ್ಲಾಕ್ ಆಫ್‌ಸೆಟ್ ಇಂಡೆಕ್ಸ್, ರಿವರ್ಸ್ಡ್ ಇಂಡೆಕ್ಸ್ ಪಟ್ಟಿಗಳಂತಹ ಸ್ಥಾನ-ಸಂವೇದಿ ಏಕಮಾನ ಪೂರ್ಣಾಂಕ ಸರಣಿ ಘಟನೆಗಳಿಗೆ ಸೂಕ್ತ.

${ ./bench.md }

## ಫೀಚರ್‌ಗಳು

- ಬಿಟ್‌-ಸಂಕುಚಿತ ನೀಳು ಅರೇ ಮತ್ತು ಯುನಾರಿ ಎಂಕೋಡೆಡ್ ಉನ್ನತ ಬಿಟ್‌ಮ್ಯಾಪ್‌ಗಳ ಸಂಯೋಜಿತ ಸಂಗ್ರಹಣೆ, ಸ್ಥಾನ ಮಾಹಿತಿ-ಸಿದ್ಧಾಂತದ ಕನಿಷ್ಠ ಮಿತಿಯಿಗೆ ಸಮೀಪ
- ನಿಯಮಿತ ಸ್ಯಾಂಪಲ್ `select1` ಇಂಡೆಕ್ಸ್, ಸ್ಥಿರ-ಸಮಯ ಯಾದೃಚಿಕ ಓದು ಮತ್ತು ವೇಗದ ಸುಕ್ರಿಯ ಹುಡುಕಾಟಕ್ಕೆ ಬೆಂಬಲ
- ಸೀರಿಯಲೈಸೇಶನ್ ಫಾರ್ಮ್ಯಾಟ್‌ನಲ್ಲಿ ಮ್ಯಾಜಿಕ್ ಸಂಖ್ಯೆ ಮತ್ತು ಆವೃತ್ತಿ ಪರಿಶೀಲನೆ, ಡೀಕೋಡ್ ಹಂತದಲ್ಲಿ ಉದ್ದ, ಪ್ಯಾಡಿಂಗ್ ಬಿಟ್‌ಗಳು, ಸ್ಯಾಂಪಲ್ ಇಂಡೆಕ್ಸ್, ಓವರ್‌ಫ್ಲೋ ಮಿತಿಗಳು ಮತ್ತು ಏಕಮಾನತೆಗೆ ಕಠಿಣ ಪರಿಶೀಲನೆ
- `EliasFanoRef` ಮೂಲಕ ಸೀರಿಯಲೈಸ್ಡ್ ಬೈಟ್‌ಗಳನ್ನು ನೇರವಾಗಿ ಒಡ್ಡಿಕೆಯಲ್ಲಿ ಪಡೆಯಲು ಅವಕಾಶ, ಹೆಚ್ಚುವರಿ ನೆನಪು-ಹಂಚಿಕೆ ಅಥವಾ ಸಮನೇರುವಿಕೆ ಅಗತ್ಯವಿಲ್ಲ
- ಶುದ್ಧ ಸುರಕ್ಷಿತ Rust ಅನುಸ್ಥಾಪನೆ, ಶೂನ್ಯ `unsafe`

## ಬಳಕೆ ಡೆಮೋ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ಏಕಮಾನವಾಗಿ ಕಡಿಮೆಯಾಗದ ಆಫ್‌ಸೆಟ್ ಸರಣಿ ನಿರ್ಮಿಸುವುದು, SST ಬ್ಲಾಕ್ ಸ್ಥಾನಗಳು ಅಥವಾ ರಿವರ್ಸ್ಡ್ ಇಂಡೆಕ್ಸ್ ಪಟ್ಟಿಗಳಂತೆ.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ಯಾದೃಚಿಕ ಓದು ಮತ್ತು ಸುಕ್ರಿಯ ಹುಡುಕಾಟ.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ಗುಂಪು ಯಾದೃಚಿಕ ಓದು.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ಸೀರಿಯಲೈಸ್ಡ್ ಬೈಟ್‌ಗಳಿಂದ ನೇರವಾಗಿ ಶೂನ್ಯ-ಕಾಪಿ ದೃಷ್ಟಿ ನಿರ್ಮಿಸುವುದು.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `EliasFano`: ನೆಲೆ-ಸಂಗ್ರಹಣೆಯ ಎಂಕೋಡಿಂಗ್-ಡೀಕೋಡಿಂಗ್ ಸ್ಟ್ರಕ್ಚರ್, `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` ಒದಗಿಸುತ್ತದೆ
- `EliasFanoRef`: ಸೀರಿಯಲೈಸ್ಡ್ ಬೈಟ್‌ಗಳು ಅಥವಾ `EliasFano` ಆಧಾರಿತ ಶೂನ್ಯ-ಕಾಪಿ ಓದಿ-ಕೇವಲ ದೃಷ್ಟಿ, `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` ಒದಗಿಸುತ್ತದೆ
- `Iter`: ಎಲ್ಲಾ ಮೌಲ್ಯಗಳನ್ನು ಅನುಕ್ರಮದಲ್ಲಿ ಕ್ರಮಿಸುವ ಐಟರೇಟರ್, `Iterator` ಮತ್ತು `ExactSizeIterator` ಅಡ್ಡಿಪಡಿಸಿದೆ
- `Error`: ಎಂಕೋಡಿಂಗ್ ಮತ್ತು ಪರಿಶೀಲನೆ ವಿಫಲವಾದಾಗ ವಾಪಸ್ಸು ನೀಡುವ ತಪ್ಪು-ಎನ್ಯೂಮ್, `Display` ಮತ್ತು `core::error::Error` ಅಡ್ಡಿಪಡಿಸಿದೆ
