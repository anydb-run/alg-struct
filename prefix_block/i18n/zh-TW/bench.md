## 效能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化）實測，全部路徑通過確定性校驗指紋一致。

- 原始樣本位元組：427563 B，編碼後位元組：137305 B（壓縮比 3.11 倍）
- `build` 建置耗時：33.29 ns/entry
- `get` 點查耗時：556.38 ns/op
- `seek` 定位耗時：678.30 ns/op
- `iter` 順序遍歷耗時：35.10 ns/entry
- `common_prefix_len` 向量路徑：21.62 ns/op
- `common_prefix_len` 標量路徑：151.20 ns/op（加速 6.99 倍）
