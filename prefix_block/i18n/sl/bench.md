## Meritve zmogljivosti

Okolje za meritve je Apple M2 Max, dejansko merjeno s konfiguracijsko datoteko `bench` (optimizirano ob vklopu polnega povezovanja); vse poti so preverjene, deterministični kontrolni odtisi so enaki.

- Izvirna velikost vzorca v bajtih: 427563 B, kodirana velikost v bajtih: 137305 B (razmerje stiskanja 3,11-krat)
- Čas izgradnje z `build`: 33,29 ns/vnos
- Čas točne poizvedbe z `get`: 556,38 ns/op
- Čas določanja položaja z `seek`: 678,30 ns/op
- Čas zaporednega prehoda z `iter`: 35,10 ns/vnos
- Vektorska pot `common_prefix_len`: 21,62 ns/op
- Skalarna pot `common_prefix_len`: 151,20 ns/op (pospešek 6,99-krat)
