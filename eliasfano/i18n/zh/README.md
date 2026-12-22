# eliasfano

面向单调非递减 `u64` 序列的紧凑 Elias-Fano 编解码库，支持 `no_std` 与零拷贝借用视图，并通过 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批量高低位拆分与还原。

适用于 SST 块偏移索引、倒排列表等空间敏感的有序整数序列场景。

${ ./bench.md }

## 特性

- 位紧凑低位数组与一元编码高位位图组合存储，空间接近信息论下界
- 定期采样 `select1` 索引，支持常数时间随机读取与快速后继查询
- 序列化格式带魔数与版本校验，解码阶段严格验证长度、填充位、采样索引、溢出边界与单调性
- 提供 `EliasFanoRef` 直接借用序列化字节，无需额外内存分配与对齐要求
- 纯安全 Rust 实现，零 `unsafe`

## 使用演示

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // 构造单调非递减偏移序列，如 SST 块位置或倒排列表。
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // 随机读取与后继查询。
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // 批量随机读取。
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // 直接从序列化字节构造零拷贝视图。
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## 接口说明

- `EliasFano`：拥有底层存储的编解码结构，提供 `from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes`、`bits_per_entry`
- `EliasFanoRef`：基于序列化字节或 `EliasFano` 的零拷贝只读视图，提供 `from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`
- `Iter`：按序遍历全部数值的迭代器，实现 `Iterator` 与 `ExactSizeIterator`
- `Error`：编码与校验失败时返回的错误枚举，实现 `Display` 与 `core::error::Error`
