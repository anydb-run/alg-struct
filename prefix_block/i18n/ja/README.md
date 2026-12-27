# prefix_block

決定論的なリスタートポイント接頭辞インクリメント順序ブロック符号化・復号ライブラリ。`no_std` およびゼロコピー借用ビューに対応。

[eliasfano](https://crates.io/crates/eliasfano) を用いてリスタートポイントのバイトオフセットをコンパクトにインデックス化し、[fearless_simd](https://crates.io/crates/fearless_simd) で隣接キーの共有接頭辞長をベクトル化計算。SST データブロックおよびコンパクトなオブジェクトメタデータブロックに適する。

${ ./bench.md }

## 機能

- 書き込みキーはバイト順で厳密に昇順であることを要求し、重複キーまたは順序が乱れたキーを拒否する
- リスタート間隔ごとに完全なキーと接頭辞インクリメント接尾辞を保存し、可変長整数符号化と組み合わせることで重複接頭辞のオーバーヘッドを低減する
- Elias-Fano 符号化でリスタートポイントのバイトオフセットをエンコードし、復号側はゼロコピービューによる二分探索で位置を特定する
- 末尾にマジックナンバー、バージョン、予約フラグ、長さチェックを付与し、切り詰め・破損・不正レイアウトの入力に対してエラーを返却してクラッシュを引き起こさない
- `get` はヒープ割り当てなしで検索し借用値スライスを返す。双方向カーソルにより順方向および逆方向の走査をサポート
- 純粋に安全な Rust 実装で `unsafe` は一切使用しない

## 使用例

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // バイト順で厳密に昇順のマルチテナントオブジェクトキーを書き込む。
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

  // ゼロコピーで検証し、ポイント検索を実行する。
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // 目標値以上となる最初のキーを特定し、後方へ走査する。
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## インターフェース説明

- `DEFAULT_RESTART_INTERVAL`：デフォルトのリスタートポイント間隔定数
- `BlockBuilder`：ブロックビルダー。`new`、`with_restart_interval`、`push`、`len`、`is_empty`、`finish`、`finish_into` を提供する
- `BlockRef`：直列化バイトに基づくゼロコピーの読み取り専用ビュー。`from_bytes`、`len`、`is_empty`、`restart_interval`、`get`、`seek`、`iter` を提供する
- `Cursor`：双方向カーソル。`valid`、`key`、`val`、`advance`、`prev`、`seek_to_first`、`seek_to_last` を提供する
- `common_prefix_len`：ベクトル命令に基づき 2 つのバイトスライスの最長共有接頭辞長を計算する
- `Error`：構築または検証に失敗した際に返されるエラー列挙型。`Display` および `core::error::Error` を実装する
