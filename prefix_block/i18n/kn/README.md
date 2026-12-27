# prefix_block

ನಿರ್ಧಾರಾತ್ಮಕ ರೀಸ್ಟಾರ್ಟ್ ಪಾಯಿಂಟ್‌ಗಳ ಪೂರ್ವಪ್ರತ್ಯಯದ ಇನ್‌ಕ್ರಿಮೆಂಟ್‌ಗಳನ್ನು ಕ್ರಮಬದ್ಧವಾಗಿ ಎನ್‌ಕೋಡ್/ಡಿಕೋಡ್ ಮಾಡುವ ಬ್ಲಾಕ್ ಲೈಬ್ರರಿ; `no_std` ಮತ್ತು ಶೂನ್ಯ-ಕಾಪಿ ಬೋರೋವ್‌ಡ್ ವ್ಯೂಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ.

[eliasfano](https://crates.io/crates/eliasfano) ಮೂಲಕ ರೀಸ್ಟಾರ್ಟ್ ಪಾಯಿಂಟ್‌ಗಳ ಬೈಟ್ ಆಫ್‌ಸೆಟ್‌ಗಳನ್ನು ಸಂಕುಚಿತವಾಗಿ ಸೂಚಿಸಿ, [fearless_simd](https://crates.io/crates/fearless_simd) ಮೂಲಕ ಪಕ್ಕದ ಕೀಗಳ ಹಂಚಿಕೊಂಡ ಪೂರ್ವಪ್ರತ್ಯಯದ ಉದ್ದವನ್ನು ವೆಕ್ಟರೈಸ್‌ಡ್ ಲೆಕ್ಕಾಚಾರದಿಂದ ನಿರ್ಧರಿಸಿ; SST ಡೇಟಾ ಬ್ಲಾಕ್‌ಗಳು ಮತ್ತು ಸಂಕುಚಿತ ಆಬ್ಜೆಕ್ಟ್ ಮೆಟಾಡೇಟಾ ಬ್ಲಾಕ್‌ಗಳಿಗೆ ಸೂಕ್ತ.

${ ./bench.md }

## ವೈಶಿಷ್ಟ್ಯಗಳು

- ಬರೆಯಲಾಗುವ ಕೀಗಳು ಬೈಟ್ ಕ್ರಮದಲ್ಲಿ ಕಡಾರ್ಥವಾಗಿ ಹೆಚ್ಚುತ್ತಿರಬೇಕು; ಪುನರಾವರ್ತಿತ ಅಥವಾ ಅಕ್ರಮ ಕ್ರಮದ ಕೀಗಳನ್ನು ನಿರಾಕರಿಸಲಾಗುತ್ತದೆ
- ರೀಸ್ಟಾರ್ಟ್ ಅಂತರಗಳಿಗೆ ಅನುಗುಣವಾಗಿ ಸಂಪೂರ್ಣ ಕೀ ಮತ್ತು ಪೂರ್ವಪ್ರತ್ಯಯದ ಇನ್‌ಕ್ರಿಮೆಂಟ್ ಪ್ರತ್ಯಯಗಳನ್ನು ಸಂಗ್ರಹಿಸಿ, ಬದಲಾಗುವ-ದೈರ್ಘ್ಯದ ಪೂರ್ಣಾಂಕ ಎನ್‌ಕೋಡಿಂಗ್‌ನೊಂದಿಗೆ ಪುನರಾವರ್ತಿತ ಪೂರ್ವಪ್ರತ್ಯಯಗಳ ಖರ್ಚನ್ನು ಕಡಿಮೆ ಮಾಡಲಾಗುತ್ತದೆ
- Elias-Fano ಎನ್‌ಕೋಡಿಂಗ್‌ನಲ್ಲಿ ರೀಸ್ಟಾರ್ಟ್ ಪಾಯಿಂಟ್‌ಗಳ ಬೈಟ್ ಆಫ್‌ಸೆಟ್‌ಗಳನ್ನು ಸಂಗ್ರಹಿಸಿ, ಡಿಕೋಡಿಂಗ್ ಭಾಗವು ಶೂನ್ಯ-ಕಾಪಿ ವ್ಯೂ ಮೂಲಕ ದ್ವಿಮಾನ ಹುಡುಕಾಟದಿಂದ ಸ್ಥಾನ ನಿರ್ಧರಿಸುತ್ತದೆ
- ಅಂತ್ಯಭಾಗದಲ್ಲಿ ಮ್ಯಾಜಿಕ್ ನಂಬರ್, ಆವೃತ್ತಿ, ಮೀಸಲು ಫ್ಲ್ಯಾಗ್‌ಗಳು ಮತ್ತು ಉದ್ದದ ಪರಿಶೀಲನೆ; ಅರ್ಧಕ್ಕೆ ಕಡಿತಗೊಂಡ, ಹಾಳಾದ ಅಥವಾ ಅಕ್ರಮ ಲೇಔಟ್‌ನ ಇನ್‌ಪುಟ್‌ಗಳಿಗೆ ಕ್ರ್ಯಾಶ್ ಉಂಟುಮಾಡದೆ ದೋಷವನ್ನು ಹಿಂತಿರುಗಿಸಲಾಗುತ್ತದೆ
- `get` ಹೀಪ್ ಆಲೋಚನೆ ಮಾಡದೆ ಹುಡುಕಿ ಬೋರೋವ್‌ಡ್ ವ್ಯೂ ಸ್ಲೈಸ್ ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ; ಅನುಕ್ರಮ ಮತ್ತು ವಿಲೋಮ ಪರಿಭ್ರಮಣೆಗೆ ದ್ವಿಮುಖ ಕರ್ಸರ್ ಅನ್ನು ಒದಗಿಸುತ್ತದೆ
- ಶುದ್ಧ ಸುರಕ್ಷಿತ Rust ಅನುಷ್ಠಾನ; ಶೂನ್ಯ `unsafe`

## ಬಳಕೆ ಪ್ರದರ್ಶನ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ಬೈಟ್ ಕ್ರಮದಲ್ಲಿ ಕಡಾರ್ಥವಾಗಿ ಹೆಚ್ಚುತ್ತಿರುವ ಬಹು-ಟೆನಂಟ್ ಆಬ್ಜೆಕ್ಟ್ ಕೀಗಳನ್ನು ಬರೆಯಿರಿ.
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

  // ಶೂನ್ಯ-ಕಾಪಿ ಪರಿಶೀಲನೆ ಮಾಡಿ ಪಾಯಿಂಟ್ ಹುಡುಕಾಟವನ್ನು ನಿರ್ವಹಿಸಿ.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ಗುರಿಗಿಂತ ದೊಡ್ಡ ಅಥವಾ ಸಮನಾದ ಮೊದಲ ಕೀಯನ್ನು ಪತ್ತೆಹಚ್ಚಿ, ನಂತರ ಮುಂದಕ್ಕೆ ಪರಿಭ್ರಮಿಸಿ.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `DEFAULT_RESTART_INTERVAL`: ಡೀಫಾಲ್ಟ್ ರೀಸ್ಟಾರ್ಟ್ ಪಾಯಿಂಟ್ ಅಂತರದ ಸ್ಥಿರಾಂಕ
- `BlockBuilder`: ಬ್ಲಾಕ್ ನಿರ್ಮಾಪಕ; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` ವಿಧಾನಗಳನ್ನು ಒದಗಿಸುತ್ತದೆ
- `BlockRef`: ಸೀರಿಯಲೈಸ್ ಮಾಡಿದ ಬೈಟ್‌ಗಳ ಮೇಲೆ ಆಧಾರಿತ ಶೂನ್ಯ-ಕಾಪಿ ಓದುವಿಕೆ-ಮಾತ್ರ ವ್ಯೂ; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` ವಿಧಾನಗಳನ್ನು ಒದಗಿಸುತ್ತದೆ
- `Cursor`: ದ್ವಿಮುಖ ಕರ್ಸರ್; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` ವಿಧಾನಗಳನ್ನು ಒದಗಿಸುತ್ತದೆ
- `common_prefix_len`：ವೆಕ್ಟರ್ ಸೂಚನೆಗಳ ಆಧಾರದ ಮೇಲೆ ಎರಡು ಬೈಟ್ ಸ್ಲೈಸ್‌ಗಳ ಅತಿ ಉದ್ದದ ಸಾಮಾನ್ಯ ಪೂರ್ವಪ್ರತಿರೂಪದ ಉದ್ದ
- `Error`：ನಿರ್ಮಾಣ ಮತ್ತು ಪರಿಶೀಲನೆ ವಿಫಲವಾದಾಗ ಹಿಂತಿರುಗಿಸುವ ದೋಷ ಎನ್ಯುಮ್, `Display` ಮತ್ತು `core::error::Error` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ
