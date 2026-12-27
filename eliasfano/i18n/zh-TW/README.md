# eliasfano

針對單調非遞減 `u64` 序列的緊湊 Elias-Fano 編解碼庫，支援 `no_std` 與零拷貝借用視圖，並透過 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批量高低位拆分與還原。

適用於 SST 區塊偏移索引、倒排清單等對空間敏感的有序整數序列情境。

${ ./bench.md }

## 功能

- 以位元緊湊低位數組與一元編碼高位位圖組合儲存，空間使用量接近資訊理論下界
- 定期採樣 `select1` 索引，支援常數時間隨機讀取與快速後繼查詢
- 序列化格式包含魔數與版本驗證，解碼階段嚴格驗證長度、填充位、採樣索引、溢界邊界與單調性
- 提供 `EliasFanoRef` 直接借用序列化位元組，無需額外記憶體配置與對齊要求
- 純安全 Rust 實作，零 `unsafe`

## 使用示範

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // 建構單調非遞減偏移序列，例如 SST 區塊位置或倒排清單。
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // 隨機讀取與後繼查詢。
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // 批量隨機讀取。
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // 直接從序列化位元組建立零拷貝視圖。
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## 介面說明

- `EliasFano`：擁有底層儲存的編解碼結構，提供 `from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes`、`bits_per_entry`
- `EliasFanoRef`：基於序列化位元組或 `EliasFano` 的零拷貝唯讀視圖，提供 `from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`
- `Iter`：依序遍歷所有數值的迭代器，實作 `Iterator` 與 `ExactSizeIterator`
- `Error`：編碼與驗證失敗時傳回的錯誤列舉，實作 `Display` 與 `core::error::Error`
