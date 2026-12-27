# eliasfano

ਮੋਨੋਟੋਨਿਕ ਗੈਰ-ਘਟਦੀ `u64` ਲੜੀਆਂ ਲਈ ਕੰਪੈਕਟ Elias-Fano ਐਨਕੋਡਿੰਗ-ਡੀਕੋਡਿੰਗ ਲਾਇਬ੍ਰੇਰੀ, ਜੋ `no_std` ਅਤੇ ਜ਼ੀਰੋ-ਕਾਪੀ ਬੋਰੋਅਡ ਵਿਊਜ਼ ਨੂੰ ਸਪੋਰਟ ਕਰਦੀ ਹੈ, ਅਤੇ [fearless_simd](https://crates.io/crates/fearless_simd) ਰਾਹੀਂ ਬੈਚ ਵਿੱਚ ਉੱਚ-ਤੇ-ਨੀਵੇਂ ਬਿੱਟਾਂ ਦੇ ਵਿਭਾਜਨ ਅਤੇ ਪੁਨਰਸਥਾਪਨ ਨੂੰ ਤੇਜ਼ ਕਰਦੀ ਹੈ।

SST ਬਲਾਕ ਆਫ਼ਸੈੱਟ ਇੰਡੈਕਸਾਂ, ਇਨਵਰਟਡ ਲਿਸਟਾਂ ਅਤੇ ਹੋਰ ਸਪੇਸ-ਸੈਂਸਟਿਵ ਕ੍ਰਮਬੱਧ ਪੂਰਨ-ਅੰਕ ਲੜੀਆਂ ਵਾਲੇ ਸੰਦਰਭਾਂ ਲਈ ਢੁਕਵੀਂ।

${ ./bench.md }

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਬਿੱਟ-ਕੰਪੈਕਟ ਨੀਵੇਂ-ਬਿੱਟ ਐਰੇ ਅਤੇ ਯੂਨਰੀ-ਕੋਡਿੰਗ ਵਾਲੇ ਉੱਚੇ-ਬਿੱਟ ਬਿੱਟਮੈਪ ਦੇ ਸੰਯੋਜਨ ਨਾਲ ਸਟੋਰੇਜ, ਜਿਸ ਦੀ ਸਪੇਸ ਸੂਚਨਾ-ਸਿਧਾਂਤਕ ਹੇਠਲੀ ਸੀਮਾ ਦੇ ਨੇੜੇ ਹੈ
- ਨਿਯਮਿਤ ਸੈਂਪਲਿੰਗ ਵਾਲਾ `select1` ਇੰਡੈਕਸ, ਜੋ ਸਥਿਰ-ਸਮੇਂ ਵਾਲੀ ਯਾਦ੍ਰਿਚਛਿਕ ਪੜ੍ਹਾਈ ਅਤੇ ਤੇਜ਼ ਸਕੈਸਰ ਕਵੇਰੀਜ਼ ਨੂੰ ਸਪੋਰਟ ਕਰਦਾ ਹੈ
- ਸੀਰੀਅਲਾਈਜ਼ੇਸ਼ਨ ਫਾਰਮੈਟ ਵਿੱਚ ਮੈਜਿਕ ਨੰਬਰ ਅਤੇ ਵਰਜ਼ਨ ਵੈਰੀਫਿਕੇਸ਼ਨ ਸ਼ਾਮਲ ਹਨ; ਡੀਕੋਡਿੰਗ ਦੌਰਾਨ ਲੰਬਾਈ, ਪੈਡਿੰਗ ਬਿੱਟਾਂ, ਸੈਂਪਲਿੰਗ ਇੰਡੈਕਸਾਂ, ਓਵਰਫਲੋ ਸੀਮਾਵਾਂ ਅਤੇ ਮੋਨੋਟੋਨਿਸਿਟੀ ਦੀ ਸਖ਼ਤੀ ਨਾਲ ਜਾਂਚ ਕੀਤੀ ਜਾਂਦੀ ਹੈ
- `EliasFanoRef` ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਨੂੰ ਸਿੱਧਾ ਬੋਰੋ ਕਰਨ ਦੀ ਸਹੂਲਤ ਦਿੰਦਾ ਹੈ, ਜਿਸ ਲਈ ਕੋਈ ਵਾਧੂ ਮੈਮੋਰੀ ਐਲੋਕੇਸ਼ਨ ਜਾਂ ਅਲਾਈਨਮੈਂਟ ਲੋੜ ਨਹੀਂ
- ਸ਼ੁੱਧ ਸੁਰੱਖਿਅਤ Rust ਕਾਰਜਾਨਵਯਨ, ਬਿਨਾਂ ਕਿਸੇ `unsafe` ਦੇ

## ਵਰਤੋਂ ਦਾ ਪ੍ਰਦਰਸ਼ਨ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ਮੋਨੋਟੋਨਿਕ ਗੈਰ-ਘਟਦੀ ਆਫ਼ਸੈੱਟ ਲੜੀ ਬਣਾਓ, ਜਿਵੇਂ SST ਬਲਾਕ ਸਥਾਨਾਂ ਜਾਂ ਇਨਵਰਟਡ ਲਿਸਟਾਂ।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ਯਾਦ੍ਰਿਚਛਿਕ ਪੜ੍ਹਾਈ ਅਤੇ ਸਕੈਸਰ ਕਵੇਰੀਆਂ।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ਬੈਚ ਵਿੱਚ ਯਾਦ੍ਰਿਚਛਿਕ ਪੜ੍ਹਾਈ।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਤੋਂ ਸਿੱਧਾ ਜ਼ੀਰੋ-ਕਾਪੀ ਵਿਊ ਬਣਾਓ।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ਇੰਟਰਫੇਸ ਵੇਰਵਾ

- `EliasFano`: ਅੰਡਰਲਾਈੰਗ ਸਟੋਰੇਜ ਵਾਲੀ ਐਨਕੋਡਿੰਗ-ਡੀਕੋਡਿੰਗ ਸੰਰਚਨਾ, ਜੋ `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` ਅਤੇ `bits_per_entry` ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ
- `EliasFanoRef`: ਸੀਰੀਅਲਾਈਜ਼ ਕੀਤੇ ਬਾਈਟਾਂ ਜਾਂ `EliasFano` ਉੱਤੇ ਆਧਾਰਿਤ ਜ਼ੀਰੋ-ਕਾਪੀ ਕੇਵਲ-ਪੜ੍ਹਾਈ ਵਿਊ, ਜੋ `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` ਅਤੇ `max_val` ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ
- `Iter`: ਸਾਰੇ ਮੁੱਲਾਂ ਨੂੰ ਕ੍ਰਮਵਾਰ ਟ੍ਰੈਵਰਸ ਕਰਨ ਵਾਲਾ ਇਟਰੇਟਰ, ਜੋ `Iterator` ਅਤੇ `ExactSizeIterator` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ
- `Error`：ਕੋਡਿੰਗ ਅਤੇ ਸਤਿਆਪਨ ਵਿੱਚ ਅਸਫਲਤਾ ਹੋਣ ’ਤੇ ਵਾਪਸ ਕੀਤਾ ਜਾਣ ਵਾਲਾ ਤਰੁੱਟੀ ਐਨਿਊਮ, `Display` ਅਤੇ `core::error::Error` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ
