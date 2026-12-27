## Testování výkonu

Testovací prostředí: Apple M2 Max. Měření proběhlo s konfiguračním souborem `bench` (optimalizace při zapnutém úplném propojení); všechny cesty prošly ověřením deterministických výsledků – otisky jsou shodné.

- Spotřeba místa: 6,48 bitů/záznam (přibližně 9,88× menší než původní 64bitové celé číslo)
- Kódování vektoru `from_sorted`: 2,41 ns/položka
- Kódování skaláru `from_sorted`: 2,41 ns/položka
- Náhodné čtení jednoho bodu `get`: 17,73 ns/operace
- Hromadné čtení `get_batch`: 20,00 ns/operace
- Hledání následníku `next_geq`: 50,11 ns/operace
- Pořadové iterování `iter`: 1,51 ns/položka
