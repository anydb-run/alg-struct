# prefix_block

確定性重啟點前綴增量有序區塊編解碼庫，支援 `no_std` 與零拷貝借用視圖。

使用 [eliasfano](https://crates.io/crates/eliasfano) 緊湊索引重啟點位元組偏移，使用 [fearless_simd](https://crates.io/crates/fearless_simd) 向量化計算相鄰鍵共享前綴長度，適合 SST 資料區塊與緊湊物件中繼資料區塊。

${ ./bench.md }

## 功能

- 嚴格要求寫入鍵按位元組序遞增，拒絕重複或亂序鍵
- 按重啟間隔儲存完整鍵與前綴增量後綴，結合變長整數編碼降低重複前綴開銷
- 使用 Elias-Fano 編碼重啟點位元組偏移，解碼端透過零拷貝視圖進行二分定位
- 尾部包含魔數、版本、保留旗標與長度校驗，對截斷、損毀或非法佈局輸入回傳錯誤而不觸發崩潰
- `get` 無堆分配搜尋並回傳借用值切片，提供雙向游標支援順序與反向遍歷
- 純安全 Rust 實作，零 `unsafe`

## 使用示範

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // 寫入按位元組序嚴格遞增的多租戶物件鍵。
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // 零拷貝校驗並執行點查。
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // 定位到首個大於或等於目標的鍵並向後遍歷。
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## 介面說明

- `DEFAULT_RESTART_INTERVAL`：預設重啟點間隔常數
- `BlockBuilder`：區塊建構器，提供 `new`、`with_restart_interval`、`push`、`len`、`is_empty`、`finish`、`finish_into`
- `BlockRef`：基於序列化位元組的零拷貝唯讀視圖，提供 `from_bytes`、`len`、`is_empty`、`restart_interval`、`get`、`seek`、`iter`
- `Cursor`：雙向游標，提供 `valid`、`key`、`val`、`advance`、`prev`、`seek_to_first`、`seek_to_last`
- `common_prefix_len`：基於向量指令計算兩個位元組切片的最長共享前綴長度
- `Error`：建構與校驗失敗時回傳的錯誤列舉，實作 `Display` 與 `core::error::Error`
