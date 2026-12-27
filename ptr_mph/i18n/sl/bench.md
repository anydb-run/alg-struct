## Meritve zmogljivosti

Meritve so bile izvedene na Apple M2 Max s profilom `bench` (z optimizacijo ob vklopu polnega povezovanja). Vzorcu dvesto tisoč ključev je bila opravljena popolna preverjanja bijektivnosti ter konsistentnosti vektorjev in skalarjev.

- Prostorska zahtevanost: 2,662 bita/ključ
- Čas izdelave: 15,79 ms
- Posamezno iskanje v `index_hash`: 4,91 ns/op
- Iskanje z ogledom brez kopiranja v `PtrMphRef::index_hash`: 4,05 ns/op
- Vektorsko masovno iskanje v `index_batch`: 3,68 ns/op
- Skalarno masovno iskanje v `index_batch`: 3,78 ns/op (pospešek 1,03-krat)
