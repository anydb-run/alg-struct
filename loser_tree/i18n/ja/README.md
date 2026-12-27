# loser_tree

ストレージエンジンのマージ圧縮とデータベースの外部ソート向けフラット配列敗者木ライブラリ。完全に安全なRust実装で`no_std`に対応し、外部依存は一切ありません。

従来のバイナリヒープではデキュー時に最大で対数回の2倍の比較が必要でしたが、敗者木は各ステップの比較回数を`ceil(log2(k))`に圧縮します。さらにキーが等しい場合はストリーム番号の昇順で安定して勝者を決定するため、LSMの階層優先度やSQLの安定マージに自然と適合します。

## 特徴

- フラットで連続した配列レイアウト：べき乗サイズの敗者インデックス配列を1つだけ維持するため、キャッシュの局所性が非常に優れています
- 安定した勝者決定セマンティクス：キーが等しい場合、常に番号が小さい入力ストリームを優先して出力します
- 追加コピー不要の置換：`replace_winner`は1回の再生成内でデキューと補充を完了します
- `unsafe`も依存も一切なく、`no_std`と`alloc`に対応しています

## 使用例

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

## インターフェース説明

- `LoserTree::with_ord`：`Ord`に基づいて最小敗者木を構築します
- `LoserTree::new`：カスタムの比較関数に基づいて敗者木を構築します
- `peek_winner`、`replace_winner`、`pop_winner`：現在の勝者の参照、置換、削除を行います
- `stream_len`、`is_empty`：入力ストリームの数と空の状態を照会します
