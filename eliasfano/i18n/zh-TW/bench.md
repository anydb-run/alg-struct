## 效能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化）實測，所有路徑均透過確定性結果校驗指紋一致。

- 空間佔用：6.48 bits/entry（相對於 64 位原始整數縮小約 9.88 倍）
- `from_sorted` 向量編碼：2.41 ns/item
- `from_sorted` 標量編碼：2.41 ns/item
- `get` 隨機單點讀取：17.73 ns/op
- `get_batch` 批次讀取：20.00 ns/op
- `next_geq` 後繼搜尋：50.11 ns/op
- `iter` 順序迭代：1.51 ns/item
