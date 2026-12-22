# loser_tree

面向存储引擎归并压缩与数据库外部排序的扁平数组败者树库，纯安全 Rust 实现并支持 `no_std`，零外部依赖。

相比传统二叉堆每次出队需要最多两倍对数次比较，败者树将每步比较次数压缩至 `ceil(log2(k))`，并在键相等时按流编号升序稳定决胜，天然契合 LSM 层级优先级与 SQL 稳定归并。

## 特性

- 扁平连续数组布局：仅维护一份幂次大小的败者索引数组，缓存局部性优异
- 稳定决胜语义：等键场景始终由编号更小的输入流优先输出
- 零额外拷贝替换：`replace_winner` 在一次回放内完成出队与补位
- 零 `unsafe` 与零依赖，支持 `no_std` 加 `alloc`

## 使用演示

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## 接口说明

- `LoserTree::with_ord`：基于 `Ord` 构造小顶败者树
- `LoserTree::new`：基于自定义比较函数构造败者树
- `peek_winner`、`replace_winner`、`pop_winner`：查看、替换与弹出当前胜者
- `stream_len`、`is_empty`：查询输入流数量与耗尽状态
