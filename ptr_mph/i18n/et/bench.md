## Tootluse hindamine

Hindamiskeskkonnaks oli Apple M2 Max; mõõtmised tehti `bench` konfiguratsioonifailiga (optimeeritud täieliku linkimise juures). 200 000 võtmega valim läbis täieliku bijektsiooni ning vektorite ja skalarite konsistentsuse kontrolli.

- Ruumikulu: 2.662 bits/key
- Ehitusaeg: 15.79 ms
- `index_hash` üksikotsing: 4.91 ns/op
- `PtrMphRef::index_hash` nullkopiaga vaateotsing: 4.05 ns/op
- `index_batch` vektorpõhine partiiotsing: 3.68 ns/op
- `index_batch` skalaripõhine partiiotsing: 3.78 ns/op (kiirendus 1.03 korda)
