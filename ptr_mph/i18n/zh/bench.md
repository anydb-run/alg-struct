## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化）实测，二十万键样本通过完整双射与向量/标量一致性校验。

- 空间占用：2.662 bits/key
- 构建耗时：15.79 ms
- `index_hash` 单点查询：4.91 ns/op
- `PtrMphRef::index_hash` 零拷贝视图查询：4.05 ns/op
- `index_batch` 向量批量查询：3.68 ns/op
- `index_batch` 标量批量查询：3.78 ns/op（加速 1.03 倍）
