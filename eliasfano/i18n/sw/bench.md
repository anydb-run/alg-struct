## Tathmini ya utendaji

Mazingira ya tathmini ni Apple M2 Max, yamepimwa kwa kutumia faili ya usanidi `bench` (inayoboreshwa wakati kiungo kikamilifu kimefunguliwa), njia zote zimepitia uthibitishaji wa matokeo yaliyo thabiti na alama zinazofanana.

- Mtindo wa nafasi: 6.48 bits/entry (kwa kulinganisha na integer asili ya biti 64, imepungua kwa takribani mara 9.88)
- Ukodishaji wa vekta wa `from_sorted`: 2.41 ns/item
- Ukodishaji wa skalari wa `from_sorted`: 2.41 ns/item
- Usomaji wa nafasi moja nasibu wa `get`: 17.73 ns/op
- Usomaji wa kundi wa `get_batch`: 20.00 ns/op
- Utafutaji wa mfuata wa `next_geq`: 50.11 ns/op
- Mzunguko wa mpangilio wa `iter`: 1.51 ns/item
