## Deuchainn Coileanaidh

Chaidh an deuchainn a dhèanamh ann an àrainn Apple M2 Max, a' cleachdadh sgrìobhainn-uidheamaich `bench`（leasachadh nuair a tha ceangal làn air a chur an sàs），agus chaidh a h-uile slighe a dhearbhadh le fingerprint de thoraidhean cinnteach a bha co-ionann.

- Glèidheadh: 6.48 bits/entry（mu 9.88 uiread nas lugha na an t-ìre slàn 64-bit thùsail）
- Còdachadh vectar `from_sorted`: 2.41 ns/item
- Còdachadh scalar `from_sorted`: 2.41 ns/item
- Lèighinn aon-phuing air thuaiream `get`: 17.73 ns/op
- Lèighinn bhuidheannach `get_batch`: 20.00 ns/op
- Lorg an ath eileamaid `next_geq`: 50.11 ns/op
- Cicload sreathach `iter`: 1.51 ns/item
