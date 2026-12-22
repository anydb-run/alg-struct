## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化）实测，全部路径通过确定性校验指纹一致。

- 原始样本字节：427563 B，编码后字节：137305 B（压缩比 3.11 倍）
- `build` 构建耗时：33.29 ns/entry
- `get` 点查耗时：556.38 ns/op
- `seek` 定位耗时：678.30 ns/op
- `iter` 顺序遍历耗时：35.10 ns/entry
- `common_prefix_len` 向量路径：21.62 ns/op
- `common_prefix_len` 标量路径：151.20 ns/op（加速 6.99 倍）
