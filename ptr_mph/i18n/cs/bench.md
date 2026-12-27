## Testování výkonu

Testovací prostředí je Apple M2 Max, měření proběhlo s konfiguračním souborem `bench` (optimalizace pro úplné spřažení); vzorek 200 000 klíčů prošel kontrolou úplné bijekce a konzistence vektorů a skalárů.

- Spotřeba místa: 2,662 bitů/klíč
- Čas sestavení: 15,79 ms
- Jednotlivý dotaz `index_hash`: 4,91 ns/op
- Dotaz přes nulkopisové zobrazení `PtrMphRef::index_hash`: 4,05 ns/op
- Hromadný vektorový dotaz `index_batch`: 3,68 ns/op
- Hromadný skalární dotaz `index_batch`: 3,78 ns/op (zrychlení 1,03×)
