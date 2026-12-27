# vec_dist

Thư viện toán tử véc-tơ hóa đa nền tảng dành cho truy xuất véc-tơ và tính toán khoảng cách cơ sở dữ liệu, triển khai hoàn toàn bằng Rust an toàn và hỗ trợ `no_std`. Tận dụng [fearless_simd](https://crates.io/crates/fearless_simd) để tăng tốc hàm hạt nhân khoảng cách cho số dấu phẩy động và lát cắt byte little-endian không sao chép, đồng thời cung cấp biến đổi Walsh–Hadamard nhanh không dùng ma trận và bộ ước lượng lượng tử hóa nhị phân một bit.

## Tính năng

- Hàm hạt nhân khoảng cách: bao gồm khoảng cách Manhattan, khoảng cách Euclid bình phương, khoảng cách Euclid, tích vô hướng, khoảng cách cosin và chuẩn hai, đồng thời cung cấp phiên bản không sao chép cho phép đọc trực tiếp lát cắt byte little-endian
- Xoay trực giao không dùng ma trận: `fwht_in_place` sử dụng phép toán bướm véc-tơ hóa để hoàn tất biến đổi Walsh–Hadamard nhanh đã chuẩn hóa ngay tại chỗ
- Lượng tử hóa nhị phân một bit: `BinaryQuantizer` và `BinaryCode` kết hợp đảo dấu tất định với xoay trực giao để nén véc-tơ chiều cao, cung cấp ước lượng không chệch cho tích vô hướng và khoảng cách Euclid bình phương
- Triển khai không dùng `unsafe`, hỗ trợ `no_std` cộng với `alloc`

## Ví dụ sử dụng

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

  // Ước lượng lượng tử hóa nhị phân một bit dựa trên xoay trực giao không dùng ma trận.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Giải thích giao diện

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: hàm tính khoảng cách cho véc-tơ dạng lát cắt
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: hàm tính khoảng cách không sao chép cho lát cắt byte thô little-endian
- `fwht_in_place`: biến đổi Walsh–Hadamard nhanh đã chuẩn hóa ngay tại chỗ
- `BinaryQuantizer` và `BinaryCode`: giao diện mã hóa và ước lượng lượng tử hóa một bit
- `Error`: liệt kê lỗi về kích thước không khớp, độ dài byte không hợp lệ và véc-tơ rỗng
