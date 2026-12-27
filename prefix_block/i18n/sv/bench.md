## Prestandaevaluering

Testmiljön är Apple M2 Max, med `bench`-profilen (optimerad vid fullständig länkning) mätt i praktiken; alla sökvägar verifierade med deterministiska kontrollfingeravtryck, samtliga överensstämmande.

- Ursprungligt antal byte: 427563 B, kodade byte: 137305 B (kompressionsförhållande 3,11)
- `build` byggningstid: 33,29 ns/entry
- `get` slagsökningstid: 556,38 ns/op
- `seek` positioneringstid: 678,30 ns/op
- `iter` sekventiell genomgångstid: 35,10 ns/entry
- `common_prefix_len` vektorväg: 21,62 ns/op
- `common_prefix_len` skalärväg: 151,20 ns/op (6,99 gånger snabbare)
