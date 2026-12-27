# flat_ht

用於資料庫雜湊連接、雜湊聚合與去重運算子的向量探測扁平雜湊表庫，純安全 Rust 實作並支援 `no_std`。借助 [fearless_simd](https://crates.io/crates/fearless_simd) 一次並行比對 16 個控制位元組，結合 7 位指紋與 87.5% 最大負載因子提升快取命中密度。

## 功能

- 16 槽向量控制組：`match_byte` 並行篩選控制位元組，一次快取行讀取即可排除絕大多數無效探測
- `FlatMultiMap`：內建嵌入式行鏈表，依不同雜湊槽位統計負載；重複鍵傾斜不會觸發無意義擴充，超過 32 位索引上限時回傳明確錯誤
- `FlatGroupTable`：為雜湊聚合與去重分配連續稠密組號，鍵資料保留在外部欄式或記憶體池緩衝區中，無需複製
- 零 `unsafe` 實作，支援 `no_std` 加 `alloc`

## 使用範例

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // 雜湊連接的建構端多值映射，支援重複鍵與空值行。
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // 雜湊聚合與去重的連續組號表。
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

## 介面說明

- `FlatMultiMap` 與 `ChainIter`：多值行鏈表雜湊表與鏈式迭代器，提供 `push_many`、`lookup`、`probe`、`probe_batch`、`clear`、`release`
- `FlatGroupTable`：稠密組號雜湊表，提供 `find`、`find_or_insert`、`clear`
- `match_byte`：16 位元組控制組向量比對函數
- `Error`：索引超出範圍錯誤列舉
