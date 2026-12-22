# ptr_mph

面向静态唯一键集合的 PtrHash 最小完美哈希库，支持 `no_std` 与零拷贝借用视图，使用 [eliasfano](https://crates.io/crates/eliasfano) 压缩溢出重映射，通过 [ihash](https://crates.io/crates/ihash) 提供字节键哈希，并借助 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批量哈希混合与引导值计算。

适用于词典索引、静态路由表、只读键值快照等追求低内存占用与常数时间定位的场景。

${ ./bench.md }

## 特性

- 采用固定宽度引导值与 60/30 偏斜分桶策略，大桶优先放置并配合有界布谷鸟驱逐
- 溢出槽位通过 [eliasfano](https://crates.io/crates/eliasfano) 编码为单调非递减序列，支持零拷贝借用查询
- 构建期检测重复哈希并拒绝输入，避免静默冲突
- 序列化格式包含魔数与版本校验，解码阶段严格验证头部字段、长度边界与重映射值域
- 提供 `PtrMphRef` 直接借用序列化字节，无需额外内存分配与对齐要求
- 纯安全 Rust 实现，零 `unsafe`

## 使用演示

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // 基于静态字符串键集合构建最小完美哈希表。
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // 验证每个键唯一映射到 0..len 内的槽位。
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // 使用 SIMD 批量混合查询索引。
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // 直接从序列化字节构造零拷贝视图。
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## 接口说明

- `PtrMph`：拥有底层存储的最小完美哈希表，提供 `from_hashes`、`from_keys`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`、`bytes`、`bits_per_key`、`to_bytes`、`from_bytes`、`as_ref`
- `PtrMphRef`：基于序列化字节或 `PtrMph` 的零拷贝只读视图，提供 `from_bytes`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`
- `Error`：构建与解码失败时返回的错误枚举，实现 `Display` 与 `core::error::Error`
