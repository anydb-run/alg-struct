# flat_ht

ਡਾਟਾਬੇਸ ਹੈਸ਼ ਜੋਇੰਟ, ਹੈਸ਼ ਐਗਰੀਗੇਸ਼ਨ ਅਤੇ ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਓਪਰੇਟਰਾਂ ਲਈ ਵੈਕਟਰ-ਪ੍ਰੋਬ ਫਲੈਟ ਹੈਸ਼ ਟੇਬਲ ਲਾਇਬ੍ਰੇਰੀ; ਸੰਪੂਰਨ ਸੁਰੱਖਿਅਤ Rust ਕਾਰਜਾਨਵਯ ਅਤੇ `no_std` ਦਾ ਸਮਰਥਨ। [fearless_simd](https://crates.io/crates/fearless_simd) ਰਾਹੀਂ ਇੱਕੋ ਵਾਰੀ 16 ਕੰਟਰੋਲ ਬਾਈਟਾਂ ਦੀ ਸਮਾਂਤਰ ਮੈਚਿੰਗ, 7-ਬਿੱਟ ਫਿੰਗਰਪ੍ਰਿੰਟ ਅਤੇ 87.5% ਅਧਿਕਤਮ ਲੋਡ ਫੈਕਟਰ ਨਾਲ ਕੈਸ਼ ਹਿੱਟ ਘਣਤਾ ਵਿੱਚ ਸੁਧਾਰ।

## ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- 16-ਸਲਾਟ ਵੈਕਟਰ ਕੰਟਰੋਲ ਗਰੁੱਪ: `match_byte` ਕੰਟਰੋਲ ਬਾਈਟਾਂ ਦੀ ਸਮਾਂਤਰ ਫਿਲਟਰਿੰਗ ਕਰਦਾ ਹੈ, ਇੱਕ ਕੈਸ਼ ਲਾਈਨ ਪੜ੍ਹਾਈ ਨਾਲ ਜ਼ਿਆਦਾਤਰ ਅਠੂਕ ਪ੍ਰੋਬ ਹਟਾ ਦਿੱਤੇ ਜਾਂਦੇ ਹਨ
- `FlatMultiMap`: ਅੰਦਰੂਨੀ ਏਮਬੈਡਡ ਰੋ-ਲਿੰਕਡ ਲਿਸਟ, ਵੱਖ-ਵੱਖ ਹੈਸ਼ ਸਲਾਟਾਂ ਅਨੁਸਾਰ ਲੋਡ ਦਾ ਅੰਕੜਾ; ਦੁਹਰਾਏ ਕੀਜ਼ ਕਾਰਨ ਝੁਕਾਅ ਹੋਣ 'ਤੇ ਵੀ ਬੇਮਤਲਬ ਵਿਸਤਾਰ ਨਹੀਂ ਹੁੰਦਾ, 32-ਬਿੱਟ ਇੰਡੈਕਸ ਸੀਮਾ ਪਾਰ ਹੋਣ 'ਤੇ ਸਪਸ਼ਟ ਤਰੁੱਟੀ ਵਾਪਸ ਕਰਦਾ ਹੈ
- `FlatGroupTable`: ਹੈਸ਼ ਐਗਰੀਗੇਸ਼ਨ ਅਤੇ ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਲਈ ਲਗਾਤਾਰ ਸੰਘਣੇ ਗਰੁੱਪ-ਨੰਬਰ ਅਲਾਟ ਕਰਦਾ ਹੈ; ਕੀ-ਡਾਟਾ ਬਾਹਰੀ ਕਾਲਮ-ਆਧਾਰਿਤ ਜਾਂ ਮੈਮੋਰੀ-ਪੂਲ ਬਫ਼ਰ ਵਿੱਚ ਰਹਿੰਦਾ ਹੈ, ਨਕਲ ਦੀ ਲੋੜ ਨਹੀਂ
- ਸਿਫ਼ਰ `unsafe` ਕਾਰਜਾਨਵਯ, `no_std` + `alloc` ਦਾ ਸਮਰਥਨ

## ਵਰਤੋਂ ਦਾ ਨਮੂਨਾ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ਹੈਸ਼ ਜੋਇੰਟ ਬਿਲਡ ਪਾਸੇ ਲਈ ਮਲਟੀ-ਵੈਲਿਊ ਮੈਪਿੰਗ, ਦੁਹਰਾਏ ਕੀਜ਼ ਅਤੇ null-ਰੋ ਕਤਾਰਾਂ ਦਾ ਸਮਰਥਨ।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ਹੈਸ਼ ਐਗਰੀਗੇਸ਼ਨ ਅਤੇ ਡਿਡੁਪਲੀਕੇਸ਼ਨ ਲਈ ਲਗਾਤਾਰ ਗਰੁੱਪ-ਨੰਬਰ ਟੇਬਲ।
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

## ਇੰਟਰਫੇਸ ਵੇਰਵਾ

- `FlatMultiMap` ਅਤੇ `ChainIter`: ਮਲਟੀ-ਵੈਲਿਊ ਰੋ-ਲਿੰਕਡ ਲਿਸਟ ਹੈਸ਼ ਟੇਬਲ ਅਤੇ ਲਿੰਕਡ ਇਟਰੇਟਰ; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` ਪ੍ਰਦਾਨ ਕਰਦੇ ਹਨ
- `FlatGroupTable`: ਸੰਘਣੇ ਗਰੁੱਪ-ਨੰਬਰ ਹੈਸ਼ ਟੇਬਲ; `find`, `find_or_insert`, `clear` ਪ੍ਰਦਾਨ ਕਰਦੀ ਹੈ
- `match_byte`: 16-ਬਾਈਟ ਕੰਟਰੋਲ ਗਰੁੱਪ ਵੈਕਟਰ ਮੈਚਿੰਗ ਫੰਕਸ਼ਨ
- `Error`: ਇੰਡੈਕਸ ਸੀਮਾ-ਪਾਰ ਤਰੁੱਟੀ ਐਨਿਊਮ
