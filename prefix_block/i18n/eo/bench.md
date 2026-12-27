## Rendimentaj provoj

La provmedio estas Apple M2 Max, per la `bench`-agordfajlo (optimumigita por plena ligado) reale testita; ĉiuj vojoj konfirmiĝis identaj laŭ determinisma kontrolsumo.

- Originalaj bajtoj: 427563 B, postkodataj bajtoj: 137305 B (kunprem-racio 3.11-foje)
- `build` konstru-daŭro: 33.29 ns/entry
- `get` punkta-serĉa daŭro: 556.38 ns/op
- `seek` lokiga daŭro: 678.30 ns/op
- `iter` sekva-trairada daŭro: 35.10 ns/entry
- `common_prefix_len` vektora vojo: 21.62 ns/op
- `common_prefix_len` skalaro vojo: 151.20 ns/op (6.99-foja akcelo)
