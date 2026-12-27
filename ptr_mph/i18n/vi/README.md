# ptr_mph

Thư viện băm hoàn hảo tối thiểu PtrHash dành cho tập hợp khóa duy nhất tĩnh, hỗ trợ `no_std` và chế độ xem mượn không sao chép, sử dụng [eliasfano](https://crates.io/crates/eliasfano) để nén ánh xạ lại tràn, cung cấp băm khóa byte qua [ihash](https://crates.io/crates/ihash), đồng thời tận dụng [fearless_simd](https://crates.io/crates/fearless_simd) để tăng tốc trộn băm hàng loạt và tính toán giá trị dẫn hướng.

Áp dụng cho các kịch bản đòi hỏi mức sử dụng bộ nhớ thấp và định vị trong thời gian hằng số, chẳng hạn như chỉ mục từ điển, bảng định tuyến tĩnh và ảnh chụp khóa-giá trị chỉ đọc.

${ ./bench.md }

## Tính năng

- Sử dụng giá trị dẫn hướng độ rộng cố định và chiến lược phân thùng lệch 60/30, ưu tiên đặt các thùng lớn kết hợp với cơ chế trục xuất cuckoo có giới hạn
- Các vị trí tràn được mã hóa thành chuỗi không giảm đơn điệu bằng [eliasfano](https://crates.io/crates/eliasfano), hỗ trợ truy vấn mượn không sao chép
- Phát hiện băm trùng lặp trong giai đoạn xây dựng và từ chối đầu vào để tránh xung đột âm thầm
- Định dạng tuần tự hóa bao gồm số ma thuật và kiểm tra phiên bản; giai đoạn giải mã xác minh nghiêm ngặt các trường đầu, giới hạn độ dài và miền giá trị ánh xạ lại
- Cung cấp `PtrMphRef` để mượn trực tiếp các byte đã tuần tự hóa mà không cần cấp phát bộ nhớ bổ sung hay yêu cầu căn chỉnh
- Triển khai hoàn toàn bằng Rust an toàn, không dùng `unsafe`

## Ví dụ sử dụng

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Xây dựng bảng băm hoàn hảo tối thiểu dựa trên tập hợp các khóa chuỗi tĩnh.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Xác minh mỗi khóa được ánh xạ duy nhất đến một vị trí trong khoảng 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Sử dụng SIMD để trộn hàng loạt các chỉ mục truy vấn.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Xây dựng chế độ xem không sao chép trực tiếp từ các byte đã tuần tự hóa.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Mô tả giao diện

- `PtrMph`: Bảng băm hoàn hảo tối thiểu sở hữu bộ lưu trữ cơ sở, cung cấp `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: Chế độ xem chỉ đọc không sao chép dựa trên các byte đã tuần tự hóa hoặc `PtrMph`, cung cấp `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: Kiểu liệt kê lỗi trả về khi xây dựng hoặc giải mã thất bại, triển khai `Display` và `core::error::Error`
