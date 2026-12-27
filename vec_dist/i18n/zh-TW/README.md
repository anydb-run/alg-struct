# vec_dist

一個針對向量檢索與資料庫距離計算的跨平台向量化運算子庫，以純安全的 Rust 實現並支援 `no_std`。借助 [fearless_simd](https://crates.io/crates/fearless_simd) 加速浮點數與零拷貝小端位元組切片距離核心函式，並提供無矩陣快速沃爾什-阿達瑪變換與一比特二值量化估計器。

## 功能

- 距離核心函式：涵蓋曼哈頓距離、平方歐氏距離、歐氏距離、內積、餘弦距離與二範數，同時提供直接讀取小端位元組切片的零拷貝版本
- 無矩陣正交旋轉：`fwht_in_place` 使用向量化蝶形運算，原地完成歸一化快速沃爾什-阿達瑪變換
- 一比特二值量化：`BinaryQuantizer` 與 `BinaryCode` 結合確定性符號翻轉與正交旋轉壓縮高維向量，提供內積與平方歐氏距離的無偏估計
- 零 `unsafe` 實現，支援 `no_std` 加 `alloc`

## 使用範例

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

  // 基於無矩陣正交旋轉的一比特二值量化估計。
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## 介面說明

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`：切片向量距離函式
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`：小端原始位元組切片的零拷貝距離函式
- `fwht_in_place`：原地歸一化快速沃爾什-阿達瑪變換
- `BinaryQuantizer` 與 `BinaryCode`：一比特量化編碼與估計介面
- `Error`：維度不匹配、位元組長度無效與空向量錯誤的列舉類型
