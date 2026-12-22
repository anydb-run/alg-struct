# 字节前缀索引

`PrefixIndex` 为读多写少的路由表和订阅表构建不可变快照。它把相邻分支放在连续的节点区间，公共路径只保存一份。查询沿一条路径匹配，不分配内存，不依赖字符编码。

## 用法

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` 从短到长返回前缀的字节数和值的引用。路由先过滤失效条目，再取最后一项。订阅保留所有匹配。空前缀匹配任意键，重复前缀取最后一个值，同前缀的多个订阅者须先分组。

构建时按字节稳定排序，随后按公共前缀分组。查询遇到单分支或覆盖全部首字节的节点时直接定位，其他节点用二分查找，再比较整段标签。分支数受单字节取值范围限制，耗时随查询键长线性增长。更新需重建快照，切换期间要为新旧索引和构建缓冲同时预留内存。
