# loser_tree

針對儲存引擎歸併壓縮與資料庫外部排序的扁平陣列敗者樹套件，採用純安全 Rust 實作並支援 `no_std`，無任何外部依賴。

相對於傳統二叉堆每次出隊最多需要兩倍對數次比較，敗者樹將每一步的比較次數壓縮至 `ceil(log2(k))`，並在鍵值相等時依照流編號升序穩定決勝，天然契合 LSM 階層優先級與 SQL 穩定歸併。

## 功能

- 扁平連續陣列配置：僅維護一份大小為次冪的敗者索引陣列，具有極佳的快取局部性
- 穩定決勝語義：鍵值相等時，始終由編號較小的輸入流優先輸出
- 零額外拷貝替換：`replace_winner` 可在一次回放內完成出隊與補位
- 不含 `unsafe` 與任何依賴，支援 `no_std` 加 `alloc`

## 使用範例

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

## 介面說明

- `LoserTree::with_ord`：根據 `Ord` 建立小根敗者樹
- `LoserTree::new`：根據自訂比較函式建立敗者樹
- `peek_winner`、`replace_winner`、`pop_winner`：檢視、替換與彈出目前的勝者
- `stream_len`、`is_empty`：查詢輸入流數量與是否已耗盡
