## Đánh giá hiệu năng

Môi trường đánh giá là Apple M2 Max, sử dụng cấu hình `bench` (tối ưu hóa khi bật liên kết toàn phần) để đo lường thực tế, tất cả các đường dẫn đều vượt qua xác minh kết quả xác định, dấu vân tay nhất quán.

- Không gian chiếm dụng: 6.48 bits/entry (nhỏ hơn khoảng 9.88 lần so với số nguyên gốc 64 bit)
- `from_sorted` mã hóa vector: 2.41 ns/item
- `from_sorted` mã hóa vô hướng: 2.41 ns/item
- `get` đọc ngẫu nhiên một điểm: 17.73 ns/op
- `get_batch` đọc theo lô: 20.00 ns/op
- `next_geq` tìm kiếm phần tử kế tiếp: 50.11 ns/op
- `iter` lặp tuần tự: 1.51 ns/item
