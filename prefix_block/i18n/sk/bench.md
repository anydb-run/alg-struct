## Hodnotenie výkonu

Hodnotenie sa uskutočnilo na Apple M2 Max s použitím konfiguračného súboru `bench` (so zapnutou optimalizáciou pri úplnom prepojení) a všetky cesty prešli deterministickou kontrolou zhody odtlačkov.

- Pôvodná veľkosť vzorky: 427563 B, zakódovaná veľkosť: 137305 B (stupeň kompresie 3,11-násobok)
- Čas zostavenia pomocou `build`: 33.29 ns/entry
- Čas bodového vyhľadania pomocou `get`: 556.38 ns/op
- Čas lokalizácie pomocou `seek`: 678.30 ns/op
- Čas sekvenčného prechádzania pomocou `iter`: 35.10 ns/entry
- Cesta vektora `common_prefix_len`: 21.62 ns/op
- Cesta skalára `common_prefix_len`: 151.20 ns/op (zrýchlenie 6,99-násobok)
