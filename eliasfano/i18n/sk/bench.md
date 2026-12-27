## Testovanie výkonu

Testovacie prostredie je Apple M2 Max; merania sa vykonali s konfiguračným súborom `bench` (optimalizácia pri zapnutom úplnom prepojení). Všetky cesty prešli overením deterministických výsledkov a ich otlačky sú zhodné.

- Priestorová náročnosť: 6,48 bitov/záznam (približne 9,88-krát menšia v porovnaní s pôvodným 64-bitovým celým číslom)
- Vektorové kódovanie `from_sorted`: 2,41 ns/položka
- Skalárne kódovanie `from_sorted`: 2,41 ns/položka
- Náhodné čítanie jedného bodu `get`: 17,73 ns/operácia
- Hromadné čítanie `get_batch`: 20,00 ns/operácia
- Hľadanie nasledujúceho prvku `next_geq`: 50,11 ns/operácia
- Sekvenčná iterácia `iter`: 1,51 ns/položka
