# loser_tree

Thư viện cây thua cuộc (loser tree) dạng mảng phẳng, phục vụ hợp nhất nén ở engine lưu trữ và sắp xếp ngoài của cơ sở dữ liệu, triển khai hoàn toàn bằng Rust an toàn, hỗ trợ `no_std`, không phụ thuộc bên ngoài

So với heap nhị phân truyền thống — mỗi lần dequeue cần tới gấp đôi số so sánh logarit — cây thua cuộc nén số so sánh mỗi bước xuống còn `ceil(log2(k))`, đồng thời khi các khóa bằng nhau sẽ quyết định ổn định theo thứ tự tăng dần của số hiệu luồng, vốn rất ăn khớp với ưu tiên phân cấp LSM và hợp nhất ổn định trong SQL

## Tính năng

- Bố cục mảng phẳng liên tục: chỉ duy trì một mảng chỉ mục thua cuộc có kích thước là lũy thừa của 2, tính cục bộ bộ đệm xuất sắc
- Ngữ nghĩa quyết định ổn định: khi các khóa bằng nhau, luồng đầu vào có số hiệu nhỏ hơn luôn được ưu tiên xuất ra
- Thay thế không cần sao chép thêm: `replace_winner` hoàn thành cả việc dequeue và bù vị trong một lượt phát lại duy nhất
- Không dùng `unsafe`, không phụ thuộc, hỗ trợ `no_std` kết hợp `alloc`

## Minh họa sử dụng

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Giải thích giao diện

- `LoserTree::with_ord`: xây dựng cây thua cuộc min-heap dựa trên `Ord`
- `LoserTree::new`: xây dựng cây thua cuộc dựa trên hàm so sánh tùy chỉnh
- `peek_winner`, `replace_winner`, `pop_winner`: xem, thay thế và loại bỏ người chiến thắng hiện tại
- `stream_len`, `is_empty`: truy vấn số lượng luồng đầu vào và trạng thái đã cạn kiệt
