# eliasfano

Thư viện mã hóa/giải mã Elias-Fano gọn nhẹ dành cho chuỗi `u64` đơn điệu không giảm, hỗ trợ `no_std` và chế độ mượn xem không sao chép, đồng thời tăng tốc cho việc tách và khôi phục hàng loạt bit bậc cao/thấp thông qua [fearless_simd](https://crates.io/crates/fearless_simd).

Phù hợp với các trường hợp chuỗi số nguyên có thứ tự nhạy cảm về không gian như chỉ mục độ lệch khối SST, danh sách nghịch đảo, v.v.

${ ./bench.md }

## Tính năng

- Kết hợp mảng bit bậc thấp gọn nhẹ với sơ đồ bit bậc cao mã hóa unary để lưu trữ, chiếm không gian gần với giới hạn dưới của lý thuyết thông tin
- Dùng chỉ mục `select1` lấy mẫu định kỳ, hỗ trợ đọc ngẫu nhiên trong thời gian hằng số và truy vấn kế tiếp nhanh chóng
- Định dạng tuần tự hóa có chứa số ma thuật và kiểm tra phiên bản; giai đoạn giải mã xác minh nghiêm ngặt độ dài, bit đệm, chỉ mục lấy mẫu, ranh giới tràn và tính đơn điệu
- Cung cấp `EliasFanoRef` để trực tiếp mượn các byte đã tuần tự hóa, không cần cấp phát bộ nhớ bổ sung và không yêu cầu căn chỉnh
- Triển khai hoàn toàn bằng Rust an toàn, không dùng `unsafe`

## Ví dụ sử dụng

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Xây dựng chuỗi độ lệch đơn điệu không giảm, chẳng hạn như vị trí khối SST hoặc danh sách nghịch đảo.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Đọc ngẫu nhiên và truy vấn kế tiếp.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Đọc ngẫu nhiên hàng loạt.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Xây dựng chế độ xem không sao chép trực tiếp từ các byte đã tuần tự hóa.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Mô tả giao diện

- `EliasFano`: Cấu trúc mã hóa/giải mã sở hữu bộ lưu trữ bên dưới, cung cấp `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Chế độ xem chỉ đọc không sao chép dựa trên các byte đã tuần tự hóa hoặc `EliasFano`, cung cấp `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Bộ lặp duyệt qua tất cả các giá trị theo thứ tự, triển khai `Iterator` và `ExactSizeIterator`
- `Error`: Kiểu liệt kê lỗi trả về khi mã hóa hoặc xác minh thất bại, triển khai `Display` và `core::error::Error`
