# prefix_block

ਨਿਰਧਾਰਤ ਰੀਸਟਾਰਟ-ਪੁਆਇੰਟ, ਪ੍ਰਿਫਿਕਸ-ਡੈਲਟਾ ਆਰਡਰਡ ਬਲੌਕ ਕੋਡਿਕ ਲਾਇਬ੍ਰੇਰੀ, `no_std` ਅਤੇ ਜ਼ੀਰੋ-ਕੋਪੀ ਬੋਰੋ-ਵਿਊ ਸਮਰਥਿਤ।

[eliasfano](https://crates.io/crates/eliasfano) ਨਾਲ ਰੀਸਟਾਰਟ-ਪੁਆਇੰਟ ਬਾਈਟ ਆਫਸੈੱਟਾਂ ਦਾ ਗੱਭੜਾ ਇੰਡੈਕਸਿੰਗ, [fearless_simd](https://crates.io/crates/fearless_simd) ਨਾਲ ਭਾੜੇ ਕੀਆਂ ਵਿਚਕਾਰ ਸਾਂਝੀ ਪ੍ਰਿਫਿਕਸ ਲੰਬਾਈ ਦੀ ਵਿਕਟੋਰਾਈਜ਼ਡ ਗਣਨਾ, SST ਡਾਟਾ ਬਲੌਕ ਅਤੇ ਗੱਭੜੇ ਆਬਜ਼ੈਕਟ ਮੈਟਾਡਾਟਾ ਬਲੌਕ ਲਈ ਢੁਕਦਾ ਹੈ।

${ ./bench.md }

## ਖਾਸੀਅਤਾਂ

- ਲਿਖੇ ਜਾਂਦੇ ਕੀਆਂ ਬਾਈਟ-ਅਨੁਕ੍ਰਮ ਵਿੱਚ ਵਧਦੇ ਹੋਣ ਦੀ ਸਖ਼ਤ ਮੰਗ, ਦੁਹਰਾਈ ਜਾਂ ਕ੍ਰਮ-ਹੀਨ ਕੀਆਂ ਅਸਵੀਕਾਰ
- ਰੀਸਟਾਰਟ ਅੰਤਰਾਲ ਪ੍ਰਤੀ ਪੂਰਾ ਕੀ ਅਤੇ ਪ੍ਰਿਫਿਕਸ-ਡੈਲਟਾ ਸਫ਼ਿਕਸ ਸੰਭਾਲ, ਚਲਾਤਮਿਕ-ਲੰਬਾਈ ਅੰਕ ਏਨਕੋਡਿੰਗ ਨਾਲ ਦੁਹਰਾਏ ਪ੍ਰਿਫਿਕਸ ਦਾ ਓਵਰਹੈਡ ਘੱਟਾਇਆ ਜਾਂਦਾ ਹੈ
- Elias-Fano ਏਨਕੋਡਿੰਗ ਨਾਲ ਰੀਸਟਾਰਟ-ਪੁਆਇੰਟ ਬਾਈਟ ਆਫਸੈੱਟ, ਡੀ-ਕੋਡਿੰਗ ਪਾਸੇ ਜ਼ੀਰੋ-ਕੋਪੀ ਵਿਊ ਰਾਹੀਂ ਬਾਈਨਰੀ ਖੋਜ ਨਾਲ ਪਿਠਾਂ
- ਆਖਰੀ ਵਿੱਚ ਮੈਜਿਕ ਨੰਬਰ, ਵਰਜਨ, ਰਿਜ਼ਰਵਡ ਫਲੈਗ ਅਤੇ ਲੰਬਾਈ ਚੈੱਕਸਮ; ਛੁੰਟੇ, ਖਰਾਬ ਜਾਂ ਅਵਿਧ ਵਿਵਸਥਾ ਆਵੇਜ਼ ਲਈ ਗਲਤੀ ਮੋੜੀ ਜਾਂਦੀ ਹੈ, ਕ੍ਰੈਸ਼ ਤੋਂ ਬਚਾਅ
- `get` ਬਿਨਾਂ ਹੀਪ ਅਲੋਕੇਸ਼ਨ ਖੋਜ ਕਰਕੇ ਬੋਰੋਡ ਵੈਲਿਊ ਸਲਾਈਸ ਮੋੜਦਾ ਹੈ, ਦੋ-ਦਿਸ਼ਾ ਯੂਰਸਰ ਪ੍ਰਦਾਨ ਕਰਕੇ ਕ੍ਰਮਵਾਰ ਅਤੇ ਉਲਟ ਕ੍ਰਮ ਟ੍ਰੈਵਰਸਲ ਸਮਰਥਿਤ
- ਸੁਰੱਖਿਅਤ Rust ਅਮਲ, ਜ਼ੀਰੋ `unsafe`

## ਵਰਤੋਂ ਦਰਸਾਈ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ਬਾਈਟ-ਅਨੁਕ੍ਰਮ ਵਿੱਚ ਸਖ਼ਤ ਵਾਧਾ ਕਰਦੇ ਮਲਟੀ-ਟੈਨੰਟ ਆਬਜ਼ੈਕਟ ਕੀ ਲਿਖੇ ਜਾਂਦੇ ਹਨ।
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

  // ਜ਼ੀਰੋ-ਕੋਪੀ ਪ੍ਰਮਾਣਿਕਤਾ ਅਤੇ ਪੁਆਇੰਟ ਖੋਜ ਚਾਲੂ।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ਟਾਰਗੇਟ ਤੋਂ ਵੱਡਾ ਜਾਂ ਬਰਾਬਰ ਪਹਿਲੇ ਕੀ ਤੱਕ ਪਹੁੰਚੋ ਅਤੇ ਅੱਗੇ ਵਧਦਾ ਹੈ।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ਇੰਟਰਫੇਸ ਵੇਰਵੇ

- `DEFAULT_RESTART_INTERVAL`: ਡਿਫ਼ਾਲਟ ਰੀਸਟਾਰਟ-ਪੁਆਇੰਟ ਅੰਤਰਾਲ ਸਥਿਰਾਂਕ
- `BlockBuilder`: ਬਲੌਕ ਬਿਲਡਰ, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ
- `BlockRef`: ਡਿਸੀਰੀਅਲਾਈਜ਼ਡ ਬਾਈਟਾਂ 'ਤੇ ਅਧਾਰਤ ਜ਼ੀਰੋ-ਕੋਪੀ ਰੀਡ-ਓਨਲੀ ਵਿਊ, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ
- `Cursor`: ਦੋ-ਦਿਸ਼ਾ ਯੂਰਸਰ, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ
- `common_prefix_len`: ਵੈਕਟਰ ਇੰਸਟ੍ਰਿਕਸ਼ਨਾਂ 'ਤੇ ਅਧਾਰਤ ਦੋ ਬਾਈਟ ਸਲਾਈਸਾਂ ਦੀ ਸਭ ਤੋਂ ਲੰਬੀ ਸਾਂਝੀ ਪ੍ਰਿਫਿਕਸ ਲੰਬਾਈ ਦੀ ਗਣਨਾ
- `Error`: ਬਿਲਡ ਅਤੇ ਪ੍ਰਮਾਣਿਕਤਾ ਅਸਫ਼ਲਤਾ ਸਮੇਂ ਮੋੜੀ ਜਾਣ ਵਾਲੀ ਗਲਤੀ ਏਨਮ, `Display` ਅਤੇ `core::error::Error` ਅਮਲ
