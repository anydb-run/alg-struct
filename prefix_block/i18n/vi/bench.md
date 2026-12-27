## Đánh giá hiệu năng

Môi trường đánh giá là Apple M2 Max, sử dụng tệp cấu hình `bench` (tối ưu khi bật liên kết toàn phần) để đo thực tế, tất cả các đường dẫn đều nhất quán về chỉ mục kiểm tra tính xác định.

- Byte mẫu gốc: 427563 B, byte sau mã hóa: 137305 B (tỷ lệ nén 3,11 lần)
- Thời gian xây dựng `build`: 33,29 ns/entry
- Thời gian tra điểm `get`: 556,38 ns/op
- Thời gian định vị `seek`: 678,30 ns/op
- Thời gian duyệt tuần tự `iter`: 35,10 ns/entry
- Đường dẫn vector `common_prefix_len`: 21,62 ns/op
- Đường dẫn vô hướng `common_prefix_len`: 151,20 ns/op (tăng tốc 6,99 lần)
