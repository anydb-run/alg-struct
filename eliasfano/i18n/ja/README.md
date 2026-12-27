# eliasfano

単調非減少の `u64` 配列向けコンパクトな Elias-Fano 符号化・復号ライブラリ。`no_std` およびゼロコピーの借用ビューに対応し、[fearless_simd](https://crates.io/crates/fearless_simd) によりバッチの上位・下位ビット分割と復元を高速化します。

SST ブロックのオフセットインデックスや逆インデックスリストなど、空間効率を重視する順序付き整数配列のユースケースに適用します。

${ ./bench.md }

## 特徴

- ビットコンパクトな下位ビット配列と一元符号化による上位ビットビットマップを組み合わせて保存し、空間使用量は情報理論の下限に近接します
- `select1` インデックスを定期サンプリングし、定数時間でのランダムアクセスと高速な後継クエリをサポート
- シリアライズ形式にはマジックナンバーとバージョンチェックを付与し、デコード段階で長さ、パディングビット、サンプリングインデックス、オーバーフロー境界、単調性を厳密に検証
- `EliasFanoRef` を提供し、シリアライズ済みバイトを直接借用可能。追加のメモリ割当とアライメント要件は不要
- 純粋に安全な Rust 実装、`unsafe` 不使用

## 使用例

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ブロック位置や逆インデックスリストなど、単調非減少のオフセット配列を構築。
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ランダムアクセスと後継クエリ。
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // バッチランダムアクセス。
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // シリアライズ済みバイトから直接ゼロコピービューを構築。
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## インターフェース

- `EliasFano`：基底ストレージを所有する符号化・復号構造体。`from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes`、`bits_per_entry` を提供
- `EliasFanoRef`：シリアライズ済みバイトまたは `EliasFano` を基底とするゼロコピーの読み取り専用ビュー。`from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val` を提供
- `Iter`：全数値を順に走査するイテレータ。`Iterator` と `ExactSizeIterator` を実装
- `Error`：符号化または検証に失敗した際に返されるエラー列挙型。`Display` と `core::error::Error` を実装
