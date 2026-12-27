## Hodnotenie výkonu

Hodnotenie prebehlo na Apple M2 Max s použitím konfiguračného súboru `bench` (optimalizácia pri zapnutí úplného prepojenia). Vzorka 200 000 kľúčov prešla kompletnou kontrolou bijektivity a konzistentnosti vektorov a skalárov.

- Pamäťová náročnosť: 2,662 bitov/kľúč
- Doba zostavenia: 15,79 ms
- `index_hash` – jednotlivý dopyt: 4,91 ns/op
- `PtrMphRef::index_hash` – dopyt zobrazenia bez kopírovania: 4,05 ns/op
- `index_batch` – hromadný vektorový dopyt: 3,68 ns/op
- `index_batch` – hromadný skalárny dopyt: 3,78 ns/op (zrýchlenie 1,03-krát)
