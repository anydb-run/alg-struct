# flat_ht

面向数据库哈希连接、哈希聚合与去重算子的向量探测扁平哈希表库，纯安全 Rust 实现并支持 `no_std`。借助 [fearless_simd](https://crates.io/crates/fearless_simd) 一次并行匹配 16 个控制字节，结合 7 位指纹与 87.5% 最大负载因子提升缓存命中密度。

## 特性

- 16 槽向量控制组：`match_byte` 并行过滤控制字节，一次缓存行读取即可排除绝大多数无效探测
- `FlatMultiMap`：内置嵌入式行链表，按不同哈希槽位统计负载，重复键倾斜不会触发无意义扩容，超出 32 位索引上限返回显式错误
- `FlatGroupTable`：为哈希聚合与去重分配连续稠密组号，键数据留在外部列式或内存池缓冲中无需复制
- 零 `unsafe` 实现，支持 `no_std` 加 `alloc`

## 使用演示

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // 哈希连接构建端多值映射，支持重复键与空值行。
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // 哈希聚合与去重连续组号表。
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

## 接口说明

- `FlatMultiMap` 与 `ChainIter`：多值行链表哈希表与链式迭代器，提供 `push_many`、`lookup`、`probe`、`probe_batch`、`clear`、`release`
- `FlatGroupTable`：稠密组号哈希表，提供 `find`、`find_or_insert`、`clear`
- `match_byte`：16 字节控制组向量匹配函数
- `Error`：索引超限错误枚举
