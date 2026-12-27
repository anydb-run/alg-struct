## 效能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化）實測，二十萬鍵樣本通過完整雙射與向量/標量一致性校驗。

- 空間佔用：2.662 bits/key
- 建置耗時：15.79 ms
- `index_hash` 單點查詢：4.91 ns/op
- `PtrMphRef::index_hash` 零複製檢視查詢：4.05 ns/op
- `index_batch` 向量批次查詢：3.68 ns/op
- `index_batch` 標量批次查詢：3.78 ns/op（加速 1.03 倍）
