## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化）实测，所有路径均通过确定性结果校验指纹一致。

- 空间占用：6.48 bits/entry（相对 64 位原始整数缩小约 9.88 倍）
- `from_sorted` 向量编码：2.41 ns/item
- `from_sorted` 标量编码：2.41 ns/item
- `get` 随机单点读取：17.73 ns/op
- `get_batch` 批量读取：20.00 ns/op
- `next_geq` 后继查找：50.11 ns/op
- `iter` 顺序迭代：1.51 ns/item
