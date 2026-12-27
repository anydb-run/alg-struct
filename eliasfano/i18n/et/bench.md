## Sooritushindamine

Hindamiskeskkonnaks oli Apple M2 Max, mõõtmised viidi läbi `bench` konfiguratsioonifailiga (optimeeritud täieliku linkimise korral); kõik teed läbisid deterministlike tulemuste kontrollimise, sõrmejäljed olid ühtlased.

- Ruumikasutus: 6.48 bitti/entry (võrreldes 64-bitise algse täisarvuga umbes 9,88 korda väiksem)
- `from_sorted` vektorikodeerimine: 2.41 ns/item
- `from_sorted` skaalakodeerimine: 2.41 ns/item
- `get` juhuslik ühepunktiline lugemine: 17.73 ns/op
- `get_batch` partii lugemine: 20.00 ns/op
- `next_geq` järgmise leidmine: 50.11 ns/op
- `iter` järjestikune iteratsioon: 1.51 ns/item
