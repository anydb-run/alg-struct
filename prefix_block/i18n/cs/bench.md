## Testování výkonu

Testovací prostředí: Apple M2 Max, měření pomocí konfiguračního souboru `bench` (optimalizace při zapnutém úplném propojení); všechny cesty prošly deterministickou kontrolou a jejich otisky jsou shodné.

- Původní vzorek: 427563 B, zakódovaný vzorek: 137305 B (stupeň komprese 3,11×)
- `build` – čas sestavení: 33,29 ns/entry
- `get` – čas bodového dotazu: 556,38 ns/op
- `seek` – čas vyhledání polohy: 678,30 ns/op
- `iter` – čas sekvence procházení: 35,10 ns/entry
- `common_prefix_len` – vektorová cesta: 21,62 ns/op
- `common_prefix_len` – skalární cesta: 151,20 ns/op (zrychlení 6,99×)
