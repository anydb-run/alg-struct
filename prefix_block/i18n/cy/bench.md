## Asesu perfformiad

Roedd amgylchedd yr asesu yn Apple M2 Max, gan ddefnyddio'r ffeil gosodiadau `bench` (optimised pan fydd cysylltu llawn yn cael ei alluogi); mesurwyd yn ymarferol, a phasiodd pob llwybr gyda brithnodau dilysiad derfynol cyson.

- Byddau'r sampl wreiddiol: 427563 B, byddau ar ôl codi: 137305 B (cymhareb cywasgu 3.11 gwaith)
- Amser adeiladu `build`: 33.29 ns/entry
- Amser chwiliad pwynt `get`: 556.38 ns/op
- Amser lleoliad `seek`: 678.30 ns/op
- Amser crwydro trefnus `iter`: 35.10 ns/entry
- `common_prefix_len` llwybr fector: 21.62 ns/op
- `common_prefix_len` llwybr sgalar: 151.20 ns/op (cyflymiad 6.99 gwaith)
