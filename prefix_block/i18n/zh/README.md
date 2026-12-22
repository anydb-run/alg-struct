# prefix_block

确定性重启点前缀增量有序块编解码库，支持 `no_std` 与零拷贝借用视图。

使用 [eliasfano](https://crates.io/crates/eliasfano) 紧凑索引重启点字节偏移，使用 [fearless_simd](https://crates.io/crates/fearless_simd) 向量化计算相邻键共享前缀长度，适合 SST 数据块与紧凑对象元数据块。

${ ./bench.md }

## 特性

- 严格要求写入键按字节序递增，拒绝重复或乱序键
- 按重启间隔存储完整键与前缀增量后缀，结合变长整数编码降低重复前缀开销
- 使用 Elias-Fano 编码重启点字节偏移，解码端通过零拷贝视图二分定位
- 尾部带魔数、版本、保留标志与长度校验，对截断、损坏或非法布局输入返回错误而不触发崩溃
- `get` 无堆分配查找并返回借用值切片，提供双向游标支持顺序与逆序遍历
- 纯安全 Rust 实现，零 `unsafe`

## 使用演示

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // 写入按字节序严格递增的多租户对象键。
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

  // 零拷贝校验并执行点查。
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // 定位到首个大于等于目标的键并向后遍历。
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## 接口说明

- `DEFAULT_RESTART_INTERVAL`：默认重启点间隔常量
- `BlockBuilder`：块构建器，提供 `new`、`with_restart_interval`、`push`、`len`、`is_empty`、`finish`、`finish_into`
- `BlockRef`：基于序列化字节的零拷贝只读视图，提供 `from_bytes`、`len`、`is_empty`、`restart_interval`、`get`、`seek`、`iter`
- `Cursor`：双向游标，提供 `valid`、`key`、`val`、`advance`、`prev`、`seek_to_first`、`seek_to_last`
- `common_prefix_len`：基于向量指令计算两个字节切片的最长共享前缀长度
- `Error`：构建与校验失败时返回的错误枚举，实现 `Display` 与 `core::error::Error`
