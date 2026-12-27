# vec_dist

ベクトル検索とデータベースの距離計算に用いるクロスプラットフォームなベクトル化演算子ライブラリ。完全に安全な Rust で実装されており、`no_std` にも対応。[fearless_simd](https://crates.io/crates/fearless_simd) を活用し、浮動小数点数およびゼロコピーのリトルエンディアンバイトスライスにおける距離カーネル関数を高速化。行列を用いない高速ウォルシュ・アダマール変換と 1ビット 2値量子化推定器も提供する。

## 主な機能

- 距離カーネル関数：マンハッタン距離、ユークリッド二乗距離、ユークリッド距離、内積、コサイン距離、L2ノルムをカバー。リトルエンディアンバイトスライスを直接読み込むゼロコピー版も提供
- 行列を用いない直交回転：`fwht_in_place` はベクトル化されたバタフライ演算により、正規化された高速ウォルシュ・アダマール変換をインプレースで実行
- 1ビット 2値量子化：`BinaryQuantizer` と `BinaryCode` を組み合わせ、確定的な符号反転と直交回転により高次元ベクトルを圧縮し、内積とユークリッド二乗距離の不偏推定を提供
- `unsafe` を一切使用せず、`no_std` と `alloc` に対応

## 使用例

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // 行列を用いない直交回転に基づく 1ビット 2値量子化推定。
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## インターフェース説明

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`：スライスベクトル間の距離を計算する関数
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`：リトルエンディアン形式の生バイトスライスをゼロコピーで読み取り距離を計算する関数
- `fwht_in_place`：インプレースで実行する正規化された高速ウォルシュ・アダマール変換
- `BinaryQuantizer` と `BinaryCode`：1ビット量子化の符号化および推定を行うインターフェース
- `Error`：次元の不一致、不正なバイト長、空のベクトルに関するエラー種別
