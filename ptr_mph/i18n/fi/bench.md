## Suorituskykytestaus

Testiympäristönä oli Apple M2 Max; mittaus suoritettiin käytännössä `bench`-konfiguraatiotiedostoa käyttäen (optimoitu, kun täydellinen linkitys on käytössä), ja 200 000 avaimen näyte läpäysi täyden bijektion sekä vektorin/skaalin yhtenäisyystarkistuksen.

- Muistinkäyttö: 2,662 bitti/avain
- Rakennusaika: 15,79 ms
- `index_hash`-yksittäishaku: 4,91 ns/op
- `PtrMphRef::index_hash` nollakopiointi-näkymähaku: 4,05 ns/op
- `index_batch` vektorin erähaku: 3,68 ns/op
- `index_batch` skaalarin erähaku: 3,78 ns/op (1,03-kertain nopeampi)
