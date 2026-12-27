## Đánh giá hiệu năng

Môi trường đánh giá là Apple M2 Max, dùng tệp cấu hình `bench` (tối ưu khi bật liên kết toàn phần) để đo thực tế; mẫu 200.000 khóa đã vượt qua xác minh toán đơn hoàn chỉnh và tính nhất quán vector/scalar.

- Dung lượng: 2.662 bits/key
- Thời gian xây dựng: 15.79 ms
- Truy vấn đơn điểm `index_hash`: 4.91 ns/op
- Truy vấn chế độ xem không sao chép `PtrMphRef::index_hash`: 4.05 ns/op
- Truy vấn hàng loạt vector `index_batch`: 3.68 ns/op
- Truy vấn hàng loạt scalar `index_batch`: 3.78 ns/op (tăng tốc 1.03 lần)
