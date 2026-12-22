# vec_dist

面向向量检索与数据库距离计算的跨平台向量化算子库，纯安全 Rust 实现并支持 `no_std`。借助 [fearless_simd](https://crates.io/crates/fearless_simd) 加速浮点与零拷贝小端字节切片距离核函数，并提供无矩阵快速沃尔什-阿达玛变换与一比特二值量化估计器。

## 特性

- 距离核函数：覆盖曼哈顿距离、平方欧氏距离、欧氏距离、内积、余弦距离与二范数，同时提供直接读取小端字节切片的零拷贝版本
- 无矩阵正交旋转：`fwht_in_place` 使用向量化蝶形运算原地完成归一化快速沃尔什-阿达玛变换
- 一比特二值量化：`BinaryQuantizer` 与 `BinaryCode` 结合确定性符号翻转与正交旋转压缩高维向量，提供内积与平方欧氏距离无偏估计
- 零 `unsafe` 实现，支持 `no_std` 加 `alloc`

## 使用演示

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

  // 基于无矩阵正交旋转的一比特二值量化估计。
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## 接口说明

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`：切片向量距离函数
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`：小端原始字节切片零拷贝距离函数
- `fwht_in_place`：原地归一化快速沃尔什-阿达玛变换
- `BinaryQuantizer` 与 `BinaryCode`：一比特量化编码与估计接口
- `Error`：维度不匹配、字节长度非法与空向量错误枚举
