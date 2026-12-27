## Prestasjonsmåling

Målemiljøet er Apple M2 Max, målt med konfigurasjonsfila `bench` (med full koplingstidsoptimalisering slått på); alle stiar har samsvarande fingeravtrykk etter deterministisk resultatkontroll.

- Plassbruk: 6,48 bitar/post (om lag 9,88 gonger mindre enn 64-bits rå heiltal)
- `from_sorted` vektorkoding: 2,41 ns/post
- `from_sorted` skalarkoding: 2,41 ns/post
- `get` tilfeldig enkeltpunktlesing: 17,73 ns/op
- `get_batch` partilesing: 20,00 ns/op
- `next_geq` etterfølgjarsoppslag: 50,11 ns/op
- `iter` sekvensiell iterasjon: 1,51 ns/post
