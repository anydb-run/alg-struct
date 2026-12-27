# ptr_mph

針對靜態唯一鍵集合的 PtrHash 最小完美雜湊庫，支援 `no_std` 與零複製借用檢視，使用 [eliasfano](https://crates.io/crates/eliasfano) 壓縮溢位重映射，透過 [ihash](https://crates.io/crates/ihash) 提供位元組鍵雜湊，並借重 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批次雜湊混合與引導值計算。

適用於詞典索引、靜態路由表、唯讀鍵值快照等追求低記憶體佔用與常數時間定位的場景。

${ ./bench.md }

## 特性

- 採用固定寬度引導值與 60/30 偏斜分桶策略，大桶優先放置並配合有界布谷鳥逐出
- 溢位槽位透過 [eliasfano](https://crates.io/crates/eliasfano) 編碼為單調非遞減序列，支援零複製借用查詢
- 建構期偵測重複雜湊並拒絕輸入，避免靜默衝突
- 序列化格式包含魔數與版本校驗，解碼階段嚴格驗證頭部欄位、長度邊界與重映射值域
- 提供 `PtrMphRef` 直接借用序列化位元組，無需額外記憶體分配與對齊要求
- 純安全 Rust 實作，零 `unsafe`

## 使用演示

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // 基於靜態字串鍵集合建構最小完美雜湊表。
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // 驗證每個鍵唯一映射至 0..len 內的槽位。
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // 使用 SIMD 批次混合查詢索引。
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // 直接從序列化位元組建構零複製視圖。
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## 介面說明

- `PtrMph`：擁有底層儲存的最小完美雜湊表，提供 `from_hashes`、`from_keys`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`、`bytes`、`bits_per_key`、`to_bytes`、`from_bytes`、`as_ref`
- `PtrMphRef`：基於序列化位元組或 `PtrMph` 的零複製唯讀視圖，提供 `from_bytes`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`
- `Error`：建構與解碼失敗時傳回的錯誤列舉，實作 `Display` 與 `core::error::Error`
