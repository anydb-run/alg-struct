## Teljesítményértékelés

A tesztelési környezet Apple M2 Max, a mérések a `bench` konfigurációs fájllal, teljes linkelés bekapcsolásával végzett optimalizálással készültek; minden útvonal determinisztikus ellenőrzési lenyomata azonos.

- Eredeti minta mérete: 427563 B, kódolás utáni méret: 137305 B (3,11-szeres tömörítési arány)
- `build` építési idő: 33,29 ns/entry
- `get` pontszerű lekérdezés ideje: 556,38 ns/op
- `seek` pozicionálás ideje: 678,30 ns/op
- `iter` sorrendes végigjárás ideje: 35,10 ns/entry
- `common_prefix_len` vektoros útvonal: 21,62 ns/op
- `common_prefix_len` skaláris útvonal: 151,20 ns/op (6,99-szeres gyorsítás)
