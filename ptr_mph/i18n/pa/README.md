# ptr_mph

ਸਥਿਰ ਅਨਨਿਏ ਕੁੰਜੀ-ਸਮੂਹਾਂ ਲਈ PtrHash ਨਿਊਨਤਮ ਪਰਫੈਕਟ ਹੈਸ਼ ਲਾਇਬ੍ਰੇਰੀ, ਜੋ `no_std` ਅਤੇ ਜ਼ੀਰੋ-ਕਾਪੀ ਬੋਰੋਅ ਵਿਊਜ਼ ਦਾ ਸਮਰਥਨ ਕਰਦੀ ਹੈ; [eliasfano](https://crates.io/crates/eliasfano) ਰਾਹੀਂ ਓਵਰਫਲੋ ਰੀਮੈਪਿੰਗ ਨੂੰ ਕੰਪ੍ਰੈੱਸ ਕਰਦੀ ਹੈ, [ihash](https://crates.io/crates/ihash) ਰਾਹੀਂ ਬਾਈਟ-ਕੁੰਜੀ ਹੈਸ਼ਿੰਗ ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ, ਅਤੇ [fearless_simd](https://crates.io/crates/fearless_simd) ਦੀ ਮਦਦ ਨਾਲ ਬੈਚ ਹੈਸ਼ ਮਿਸ਼ਰਣ ਅਤੇ ਗਾਈਡ ਵੈਲਿਊ ਕੰਪਿਊਟੇਸ਼ਨ ਨੂੰ ਤੇਜ਼ ਕਰਦੀ ਹੈ।

ਇਹ ਡਿਕਸ਼ਨਰੀ ਇੰਡੈਕਸਾਂ, ਸਥਿਰ ਰੂਟਿੰਗ ਟੇਬਲਾਂ ਅਤੇ ਕੇਵਲ-ਪੜ੍ਹਨਯੋਗ ਕੀ-ਵੈਲਿਊ ਸਨੈਪਸ਼ਾਟਾਂ ਵਰਗੇ ਉਹਨਾਂ ਸੰਦਰਭਾਂ ਲਈ ਢੁਕਵਾਂ ਹੈ ਜਿੱਥੇ ਘੱਟ ਮੈਮੋਰੀ ਵਰਤੋਂ ਅਤੇ ਸਥਿਰ-ਸਮੇਂ ਵਿੱਚ ਲੋਕੇਸ਼ਨ ਦੀ ਲੋੜ ਹੁੰਦੀ ਹੈ।

${ ./bench.md }

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਇਹ ਸਥਿਰ-ਚੌੜਾਈ ਗਾਈਡ ਵੈਲਿਊਜ਼ ਅਤੇ 60/30 ਝੁਕਾਈ ਹੋਈ ਬਕਿਟ ਰਣਨੀਤੀ ਵਰਤਦਾ ਹੈ; ਵੱਡੇ ਬਕਿਟਾਂ ਨੂੰ ਪਹਿਲਾਂ ਰੱਖਿਆ ਜਾਂਦਾ ਹੈ ਅਤੇ ਸੀਮਾਬੱਧ ਕੈਕੂ ਕਲੋਕ ਨਿਕਾਸੀ ਨਾਲ ਜੋੜਿਆ ਜਾਂਦਾ ਹੈ
- ਓਵਰਫਲੋ ਸਲਾਟਾਂ ਨੂੰ [eliasfano](https://crates.io/crates/eliasfano) ਰਾਹੀਂ ਮੋਨੋਟੋਨਿਕ ਗੈਰ-ਘਟਦੇ ਕ੍ਰਮ ਵਜੋਂ ਐਨਕੋਡ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਜੋ ਜ਼ੀਰੋ-ਕਾਪੀ ਬੋਰੋਅ ਕੀਤੀਆਂ ਕਵੇਰੀਆਂ ਦਾ ਸਮਰਥਨ ਕਰਦਾ ਹੈ
- ਬਿਲਡ ਕਦਮ ਵਿੱਚ ਦੁਹਰਾਈਆਂ ਹੈਸ਼ਾਂ ਦਾ ਪਤਾ ਲਾ ਕੇ ਇਨਪੁੱਟ ਰੱਦ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਜਿਸ ਨਾਲ ਚੁੱਪਚਾਪ ਟਕਰਾਅ ਤੋਂ ਬਚਾਅ ਹੁੰਦਾ ਹੈ
- ਸੀਰੀਅਲਾਈਜ਼ੇਸ਼ਨ ਫਾਰਮੈਟ ਵਿੱਚ ਮੈਜਿਕ ਨੰਬਰ ਅਤੇ ਵਰਜ਼ਨ ਜਾਂਚ ਸ਼ਾਮਲ ਹੈ, ਅਤੇ ਡੀਕੋਡਿੰਗ ਦੌਰਾਨ ਹੈਡਰ ਫੀਲਡਾਂ, ਲੰਬਾਈ ਸੀਮਾਵਾਂ ਅਤੇ ਰੀਮੈਪਿੰਗ ਵੈਲਿਊ-ਮਹਿਤਾ ਸਖ਼ਤੀ ਨਾਲ ਪੁਸ਼ਟੀ ਕੀਤਾ ਜਾਂਦਾ ਹੈ
- ਇਹ `PtrMphRef` ਰਾਹੀਂ ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਨੂੰ ਸਿੱਧਾ ਬੋਰੋ ਕਰਨ ਦੀ ਸਹੂਲਤ ਦਿੰਦਾ ਹੈ, ਜਿਸ ਲਈ ਵਾਧੂ ਮੈਮੋਰੀ ਐਲੋਕੇਸ਼ਨ ਜਾਂ ਅਲਾਈਨਮੈਂਟ ਦੀ ਲੋੜ ਨਹੀਂ ਹੈ
- ਪੂਰੀ ਤਰ੍ਹਾਂ ਸੁਰੱਖਿਅਤ Rust ਕਾਰਜਾਨਵਿਏ, ਬਿਨਾਂ `unsafe`

## ਵਰਤੋਂ ਦਾ ਪ੍ਰਦਰਸ਼ਨ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ਸਥਿਰ ਸਟ੍ਰਿੰਗ ਕੁੰਜੀ-ਸਮੂਹ ਦੇ ਆਧਾਰ ਤੇ ਨਿਊਨਤਮ ਪਰਫੈਕਟ ਹੈਸ਼ ਟੇਬਲ ਬਣਾਓ।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ਪੁਸ਼ਟੀ ਕਰੋ ਕਿ ਹਰੇਕ ਕੁੰਜੀ 0..len ਦੇ ਅੰਦਰਲੇ ਕਿਸੇ ਸਲਾਟ ਨਾਲ ਅਨਨਿਏ ਤੌਰ ਤੇ ਮੈਪ ਹੁੰਦੀ ਹੈ।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ਬੈਚ ਮਿਸ਼ਰਣ ਰਾਹੀਂ ਇੰਡੈਕਸ ਕਵੇਰੀਆਂ ਕਰੋ।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਤੋਂ ਸਿੱਧਾ ਜ਼ੀਰੋ-ਕਾਪੀ ਵਿਊ ਬਣਾਓ।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ਇੰਟਰਫੇਸ ਵਿਵਰਣ

- `PtrMph`: ਅਧੋਲੇਵਲ ਸਟੋਰੇਜ ਰੱਖਣ ਵਾਲੀ ਨਿਊਨਤਮ ਪਰਫੈਕਟ ਹੈਸ਼ ਟੇਬਲ, ਜਿਸ ਵਿੱਚ `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` ਅਤੇ `as_ref` ਮੌਜੂਦ ਹਨ
- `PtrMphRef`: ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਜਾਂ `PtrMph` ਤੇ ਆਧਾਰਿਤ ਜ਼ੀਰੋ-ਕਾਪੀ ਕੇਵਲ-ਪੜ੍ਹਨਯੋਗ ਵਿਊ, ਜਿਸ ਵਿੱਚ `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` ਅਤੇ `is_empty` ਮੌਜੂਦ ਹਨ
- `Error`: ਬਿਲਡ ਅਤੇ ਡੀਕੋਡਿੰਗ ਅਸਫਲ ਹੋਣ ਤੇ ਵਾਪਸ ਕੀਤਾ ਜਾਣ ਵਾਲਾ ਐਰਰ ਐਨਮਰੇਸ਼ਨ, ਜੋ `Display` ਅਤੇ `core::error::Error` ਲਾਗੂ ਕਰਦਾ ਹੈ
