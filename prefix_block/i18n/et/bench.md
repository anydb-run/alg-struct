## Tootsuse hindamine

Hindamiskeskkonnaks oli Apple M2 Max, kasutades `bench` konfiguratsioonifaili (optimeeritud täieliku linkimise puhul) tehtud mõõtmist; kõik teed vastavad deterministliku kontrollsumma järgi üksteisele.

- Algsed näidisbaidid: 427563 B, kodeeritud: 137305 B (kompressioonisuhe 3,11)
- `build` koostamise kulu: 33,29 ns/entry
- `get` üksikotsingu kulu: 556,38 ns/op
- `seek` asukoha leidmise kulu: 678,30 ns/op
- `iter` järjestikuse läbimise kulu: 35,10 ns/entry
- `common_prefix_len` vektoritee: 21,62 ns/op
- `common_prefix_len` skalaartee: 151,20 ns/op (kiirendus 6,99 korda)
