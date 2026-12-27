# ptr_mph

静的な一意キー集合を対象とする PtrHash 最小完全ハッシュライブラリ。`no_std` とゼロコピーの借用ビューに対応し、[eliasfano](https://crates.io/crates/eliasfano) でオーバーフロー再マッピングを圧縮、[ihash](https://crates.io/crates/ihash) でバイトキーのハッシュを提供し、[fearless_simd](https://crates.io/crates/fearless_simd) により一括ハッシュ混合とガイド値計算を高速化します。

辞書インデックス、静的ルーティングテーブル、読み取り専用キーバリュースナップショットなど、低メモリ使用量と定数時間での位置特定を求める場面に適しています。

${ ./bench.md }

## 機能

- 固定幅のガイド値と 60/30 の偏りバケット戦略を採用し、大きいバケットを優先配置して有界カッコー追い出しを併用します
- オーバーフロースロットは [eliasfano](https://crates.io/crates/eliasfano) で単調非減少列にエンコードされ、ゼロコピー借用クエリに対応します
- 構築時に重複ハッシュを検出して入力を拒否し、暗黙の衝突を防ぎます
- シリアライズ形式にはマジックナンバーとバージョン検証が含まれ、デコード段階でヘッダーフィールド・長さ境界・再マッピング値域を厳密に検証します
- シリアライズ済みバイトを直接借用する `PtrMphRef` を提供し、追加のメモリ割り当てやアライメント要件は不要です
- 純粋に安全な Rust 実装で、`unsafe` はゼロです

## 使用デモ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // 静的な文字列キー集合に基づいて最小完全ハッシュテーブルを構築します。
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // 各キーが 0..len 内のスロットに一意にマッピングされることを検証します。
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD でクエリインデックスを一括混合します。
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // シリアライズ済みバイトから直接ゼロコピービューを構築します。
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## インターフェース説明

- `PtrMph`：基盤ストレージを所有する最小完全ハッシュテーブル。`from_hashes`、`from_keys`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`、`bytes`、`bits_per_key`、`to_bytes`、`from_bytes`、`as_ref` を提供します
- `PtrMphRef`：シリアライズ済みバイトまたは `PtrMph` に基づくゼロコピー読み取り専用ビュー。`from_bytes`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty` を提供します
- `Error`：構築およびデコード失敗時に返されるエラー列挙型。`Display` と `core::error::Error` を実装します
