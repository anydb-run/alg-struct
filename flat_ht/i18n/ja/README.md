# flat_ht

データベースのハッシュ結合・ハッシュ集計・重複排除オペレーター向け、ベクトル探索対応フラットハッシュテーブルライブラリ。完全セーフなRustで実装され、`no_std`に対応。[fearless_simd](https://crates.io/crates/fearless_simd)により16個の制御バイトを一度に並列マッチングし、7ビットフィンガープリントと最大ロードファクター87.5%の組み合わせでキャッシュヒット密度を向上。

## 特徴

- 16スロットのベクトル制御グループ：`match_byte`が制御バイトを並列フィルタリングし、一度のキャッシュライン読み込みで無効な探索の大半を除外可能
- `FlatMultiMap`：組み込みの行連結リストを内蔵し、ハッシュスロットごとに負荷を統計。重複キーの偏りが無意味な拡張を引き起こすことはなく、32ビットのインデックス上限を超えると明示的なエラーを返す
- `FlatGroupTable`：ハッシュ集計・重複排除用に連続した密なグループ番号を割り当て、キーデータは外部の列形式バッファやメモリプールバッファに残るためコピー不要
- `unsafe`を一切使用せず、`no_std`＋`alloc`に対応

## 使用例

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ハッシュ結合の構築側における多値マッピング。重複キーとNULL行に対応。
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ハッシュ集計・重複排除用の連続グループ番号テーブル。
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

## インターフェース

- `FlatMultiMap`と`ChainIter`：多値行連結リストのハッシュテーブルと連鎖イテレータ。`push_many`、`lookup`、`probe`、`probe_batch`、`clear`、`release`を提供
- `FlatGroupTable`：密なグループ番号のハッシュテーブル。`find`、`find_or_insert`、`clear`を提供
- `match_byte`：16バイト制御グループのベクトルマッチング関数
- `Error`：インデックス上限超過のエラー列挙型
