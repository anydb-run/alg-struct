## パフォーマンス評価

評価環境は Apple M2 Max、`bench` 設定ファイル（リンク時最適化を全量有効）で実測。20万キーのサンプルで完全な全単射およびベクトル/スカラーの一貫性検証に合格。

- 空間使用量：2.662 bits/key
- 構築時間：15.79 ms
- `index_hash` 単一点検索：4.91 ns/op
- `PtrMphRef::index_hash` ゼロコピービュー検索：4.05 ns/op
- `index_batch` ベクトル一括検索：3.68 ns/op
- `index_batch` スカラー一括検索：3.78 ns/op（1.03 倍高速化）
