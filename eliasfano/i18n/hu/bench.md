## Teljesítményértékelés

A tesztelési környezet Apple M2 Max, a mérések a `bench` konfigurációs fájllal (teljes linkelés bekapcsolásával végzett optimalizálással) készültek; minden útvonal determinisztikus eredményellenőrzésen esett át, az ujjlenyomatok mind megegyeztek.

- Tárhelyigény: 6,48 bit/bejegyzés (a 64 bites eredeti egész számmal összehasonlítva kb. 9,88-szor kisebb)
- `from_sorted` vektoros kódolás: 2,41 ns/db
- `from_sorted` skalár kódolás: 2,41 ns/db
- `get` véletlenszerű egyedi olvasás: 17,73 ns/művelet
- `get_batch` tömeges olvasás: 20,00 ns/művelet
- `next_geq` következő elem keresése: 50,11 ns/művelet
- `iter` sorrendes iteráció: 1,51 ns/db
