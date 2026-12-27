# prefix_block

Thư viện mã hóa/giải mã khối có thứ tự tăng dần với tiền tố theo điểm khởi động lại xác định, hỗ trợ `no_std` và chế độ xem mượn không sao chép.

Sử dụng [eliasfano](https://crates.io/crates/eliasfano) để lập chỉ mục nén độ lệch byte của các điểm khởi động lại, sử dụng [fearless_simd](https://crates.io/crates/fearless_simd) để tính toán theo vector độ dài tiền tố chung của các khóa kề nhau, phù hợp cho các khối dữ liệu SST và khối siêu dữ liệu đối tượng nén.

${ ./bench.md }

## Tính năng

- Yêu cầu nghiêm ngặt các khóa được ghi phải tăng dần theo thứ tự byte, không chấp nhận khóa trùng lặp hoặc sai thứ tự
- Lưu trữ khóa đầy đủ cùng hậu tố tăng dần của tiền tố theo khoảng khởi động lại, kết hợp mã hóa số nguyên biến độ dài để giảm chi phí tiền tố trùng lặp
- Sử dụng mã Elias-Fano cho độ lệch byte của các điểm khởi động lại, bên giải mã định vị bằng tìm kiếm nhị phân qua chế độ xem không sao chép
- Đuôi chứa số ma thuật, phiên bản, cờ dự phòng và kiểm tra độ dài; với đầu vào bị cắt ngắn, hỏng hoặc có bố cục không hợp lệ sẽ trả về lỗi thay vì gây sập
- `get` thực hiện tìm kiếm không cấp phát heap và trả về lát cắt giá trị mượn, cung cấp con trỏ hai chiều hỗ trợ duyệt tuần tự và ngược chiều
- Triển khai hoàn toàn bằng Rust an toàn, không có `unsafe`

## Ví dụ sử dụng

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Ghi các khóa đối tượng đa người dùng tăng nghiêm ngặt theo thứ tự byte.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Kiểm tra không sao chép và thực hiện tra cứu điểm.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Định vị đến khóa đầu tiên lớn hơn hoặc bằng mục tiêu và duyệt về phía sau.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Mô tả giao diện

- `DEFAULT_RESTART_INTERVAL`：hằng số mặc định cho khoảng cách giữa các điểm khởi động lại
- `BlockBuilder`：trình xây dựng khối, cung cấp `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`：chế độ xem chỉ đọc không sao chép dựa trên byte đã tuần tự hóa, cung cấp `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`：con trỏ hai chiều, cung cấp `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`：tính độ dài tiền tố chung dài nhất giữa hai lát cắt byte bằng lệnh vector
- `Error`：kiểu liệt kê lỗi trả về khi xây dựng và kiểm tra thất bại, triển khai `Display` và `core::error::Error`
