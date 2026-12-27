# flat_ht

Thư viện bảng băm phẳng dò tìm theo vector dành cho các toán tử kết nối băm, tổng hợp băm và khử trùng trong cơ sở dữ liệu, được triển khai hoàn toàn bằng Rust an toàn và hỗ trợ `no_std`. Nhờ [fearless_simd](https://crates.io/crates/fearless_simd), thư viện có thể khớp song song 16 byte điều khiển cùng lúc, kết hợp dấu vân tay 7 bit và hệ số tải tối đa 87,5% để tăng mật độ khớp bộ nhớ đệm.

## Tính năng

- Nhóm điều khiển vector 16 khe: `match_byte` lọc song song các byte điều khiển, chỉ cần một lần đọc dòng bộ nhớ đệm là có thể loại bỏ phần lớn các lần dò tìm không hợp lệ
- `FlatMultiMap`: tích hợp sẵn danh sách liên kết hàng nhúng, thống kê tải theo các khe băm khác nhau; hiện tượng lệch do khóa trùng lặp sẽ không kích hoạt mở rộng dung lượng vô nghĩa, và khi vượt quá giới hạn chỉ mục 32 bit sẽ trả về lỗi rõ ràng
- `FlatGroupTable`: cấp phát các số nhóm liên tục và dày đặc cho tổng hợp băm và khử trùng, dữ liệu khóa vẫn được giữ trong định dạng cột bên ngoài hoặc bộ đệm vùng nhớ mà không cần sao chép
- Triển khai không dùng `unsafe`, hỗ trợ `no_std` cộng với `alloc`

## Ví dụ sử dụng

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Ánh xạ đa trị phía xây dựng kết nối băm, hỗ trợ khóa trùng lặp và hàng giá trị rỗng.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Bảng số nhóm liên tục cho tổng hợp băm và khử trùng.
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

## Mô tả giao diện

- `FlatMultiMap` và `ChainIter`: bảng băm danh sách liên kết hàng đa trị và trình lặp liên kết, cung cấp `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: bảng băm số nhóm dày đặc, cung cấp `find`, `find_or_insert`, `clear`
- `match_byte`: hàm khớp vector nhóm điều khiển 16 byte
- `Error`: kiểu liệt kê lỗi vượt quá giới hạn chỉ mục
