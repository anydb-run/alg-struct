# Chỉ mục tiền tố byte

`PrefixIndex` tạo các bản chụp bất biến cho bảng định tuyến và bảng đăng ký có nhiều lượt đọc hơn lượt ghi. Nó đặt các nhánh liền kề vào các khoảng nút liên tục, và chỉ lưu trữ một bản duy nhất cho các đường dùng chung. Truy vấn khớp theo một đường duy nhất, không cấp phát bộ nhớ và không phụ thuộc vào mã hóa ký tự.

## Cách sử dụng

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` trả về số byte của tiền tố và tham chiếu đến giá trị theo thứ tự từ ngắn đến dài. Bảng định tuyến lọc bỏ các mục đã hết hạn trước, sau đó lấy mục cuối cùng. Bảng đăng ký giữ lại tất cả các kết quả khớp. Tiền tố rỗng khớp với bất kỳ khóa nào, tiền tố lặp lại sẽ lấy giá trị cuối cùng, và nhiều người đăng ký có cùng tiền tố cần được nhóm lại trước.

Lúc xây dựng, các mục được sắp xếp ổn định theo byte, sau đó được nhóm theo tiền tố dùng chung. Khi truy vấn gặp nút chỉ có một nhánh hoặc nút bao phủ toàn bộ byte đầu tiên, nó sẽ định vị trực tiếp; các nút khác sử dụng tìm kiếm nhị phân, sau đó so sánh toàn bộ nhãn. Số nhánh bị giới hạn bởi phạm vi giá trị của một byte, và thời gian thực hiện tăng tuyến tính theo độ dài của khóa truy vấn. Việc cập nhật đòi hỏi phải xây dựng lại bản chụp, và trong quá trình chuyển đổi cần cấp phát bộ nhớ đồng thời cho cả chỉ mục cũ, chỉ mục mới và vùng đệm xây dựng.
