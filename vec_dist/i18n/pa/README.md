# vec_dist

ਵੈਕਟਰ ਰੀਟ੍ਰੀਵਲ ਅਤੇ ਡੇਟਾਬੇਸ ਦੂਰੀ ਗਣਨਾ ਲਈ ਕਰਾਸ-ਪਲੈਟਫਾਰਮ ਵੈਕਟਰਾਈਜ਼ਡ ਓਪਰੇਟਰ ਲਾਇਬ੍ਰੇਰੀ, ਪੂਰੀ ਤਰ੍ਹਾਂ ਸੁਰੱਖਿਅਤ Rust ਵਿੱਚ ਲਾਗੂ ਅਤੇ `no_std` ਦਾ ਸਮਰਥਨ। [fearless_simd](https://crates.io/crates/fearless_simd) ਰਾਹੀਂ ਫਲੋਟਿੰਗ ਅਤੇ ਜ਼ੀਰੋ-ਕਾਪੀ ਲਿਟਲ-ਐਂਡੀਅਨ ਬਾਈਟ ਸਲਾਈਸ ਦੂਰੀ ਕੋਰ ਫੰਕਸ਼ਨਾਂ ਦੀ ਪ੍ਰੇਰਕਤਾ, ਨਾਲ ਹੀ ਬਿਨਾਂ ਮੈਟ੍ਰਿਕਸ ਤੇਜ਼ ਵਾਲਸ਼-ਅਦਾਮਾਰ ਰੂਪਾਂਤਰਨ ਅਤੇ ਇੱਕ-ਬਿੱਟ ਦੋ-ਮੁੱਲੀ ਕੁਆਂਟਾਈਜ਼ੇਸ਼ਨ ਅਨੁਮਾਨਕ।

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਦੂਰੀ ਕੋਰ ਫੰਕਸ਼ਨ: ਮੈਨਹੈਟਨ ਦੂਰੀ, ਵਰਗ ਯੂਕਲੀਡੀਅਨ ਦੂਰੀ, ਯੂਕਲੀਡੀਅਨ ਦੂਰੀ, ਡਾਟ ਪ੍ਰੋਡਕਟ, ਕੋਸਾਈਨ ਦੂਰੀ ਅਤੇ L2 ਨਾਰਮ 'ਤੇ ਕਵਰੇਜ; ਨਾਲ ਹੀ ਲਿਟਲ-ਐਂਡੀਅਨ ਬਾਈਟ ਸਲਾਈਸ ਸਿੱਧਾ ਪੜ੍ਹਨ ਵਾਲੇ ਜ਼ੀਰੋ-ਕਾਪੀ ਸੰਸਕਰਣ
- ਬਿਨਾਂ ਮੈਟ੍ਰਿਕਸ ਆਰਥੋਗੋਨਲ ਰੋਟੇਸ਼ਨ: `fwht_in_place` ਵੈਕਟਰਾਈਜ਼ਡ ਬੱਤਰਫੁਲਾਈ ਗਣਨਾਵਾਂ ਰਾਹੀਂ ਨਾਰਮਲਾਈਜ਼ਡ ਤੇਜ਼ ਵਾਲਸ਼-ਅਦਾਮਾਰ ਰੂਪਾਂਤਰਨ ਨੂੰ ਆਪਣੀ ਥਾਂ 'ਤੇ ਪੂਰਾ ਕਰਦਾ ਹੈ
- ਇੱਕ-ਬਿੱਟ ਦੋ-ਮੁੱਲੀ ਕੁਆਂਟਾਈਜ਼ੇਸ਼ਨ: `BinaryQuantizer` ਅਤੇ `BinaryCode` ਨਿਰਧਾਰਤਾਤਮਕ ਚਿੰਨ੍ਹ ਉਲਟਾਅ ਅਤੇ ਆਰਥੋਗੋਨਲ ਰੋਟੇਸ਼ਨ ਨਾਲ ਉੱਚ-ਅਯਾਮੀ ਵੈਕਟਰਾਂ ਦਾ ਸੰਕੋਚਨ ਕਰਦੇ ਹਨ, ਡਾਟ ਪ੍ਰੋਡਕਟ ਅਤੇ ਵਰਗ ਯੂਕਲੀਡੀਅਨ ਦੂਰੀ ਲਈ ਨਿਰਪੱਖ ਅਨੁਮਾਨ ਪ੍ਰਦਾਨ ਕਰਦੇ ਹਨ
- ਜ਼ੀਰੋ `unsafe` ਲਾਗੂਕਰਨ, `no_std` ਸਮੇਤ `alloc` ਦਾ ਸਮਰਥਨ

## ਵਰਤੋਂ ਦਾ ਪ੍ਰਦਰਸ਼ਨ

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // ਬਿਨਾਂ ਮੈਟ੍ਰਿਕਸ ਆਰਥੋਗੋਨਲ ਰੋਟੇਸ਼ਨ 'ਤੇ ਆਧਾਰਿਤ ਇੱਕ-ਬਿੱਟ ਦੋ-ਮੁੱਲੀ ਕੁਆਂਟਾਈਜ਼ੇਸ਼ਨ ਅਨੁਮਾਨ।
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## ਇੰਟਰਫੇਸ ਦਾ ਵੇਰਵਾ

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: ਸਲਾਈਸ ਵੈਕਟਰ ਦੂਰੀ ਫੰਕਸ਼ਨ
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: ਲਿਟਲ-ਐਂਡੀਅਨ ਮੂਲ ਬਾਈਟ ਸਲਾਈਸ ਜ਼ੀਰੋ-ਕਾਪੀ ਦੂਰੀ ਫੰਕਸ਼ਨ
- `fwht_in_place`: ਆਪਣੀ ਥਾਂ 'ਤੇ ਨਾਰਮਲਾਈਜ਼ਡ ਤੇਜ਼ ਵਾਲਸ਼-ਅਦਾਮਾਰ ਰੂਪਾਂਤਰਨ
- `BinaryQuantizer` ਅਤੇ `BinaryCode`: ਇੱਕ-ਬਿੱਟ ਕੁਆਂਟਾਈਜ਼ੇਸ਼ਨ ਕੋਡਿੰਗ ਅਤੇ ਅਨੁਮਾਨ ਇੰਟਰਫੇਸ
- `Error`: ਅਯਾਮੀ ਅਸੰਗਤਤਾ, ਅਮਾਨ ਬਾਈਟ ਲੰਬਾਈ ਅਤੇ ਖਾਲੀ ਵੈਕਟਰ ਤਰੁੱਟੀ ਐਨਿਊਮਰੇਸ਼ਨ
