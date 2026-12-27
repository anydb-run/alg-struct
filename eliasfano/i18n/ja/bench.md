## パフォーマンス評価

評価環境は Apple M2 Max、`bench` 設定ファイル（全量リンク有効時最適化）で実測。全パスとも決定論的結果のフィンガープリント一致を検証済み。

- ストレージ使用量：6.48 bits/entry（64ビット生整数に対し約9.88倍削減）
- `from_sorted` ベクトルエンコード：2.41 ns/item
- `from_sorted` スカラーエンコード：2.41 ns/item
- `get` ランダム単一読み取り：17.73 ns/op
- `get_batch` バッチ読み取り：20.00 ns/op
- `next_geq` 後続探索：50.11 ns/op
- `iter` 順次イテレーション：1.51 ns/item
