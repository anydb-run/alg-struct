## Ytelsesmåling

Målingen ble utført på Apple M2 Max med `bench`-konfigurasjonsfilen (optimalisert når fullstendig lenking er aktivert). En prøve på 200 000 nøkler ble valideret gjennom fullstendig bijektivitet samt konsistenskontroller for vektorer og skalarer.

- Minneforbruk: 2,662 bits/nøkkel
- Byggetid: 15,79 ms
- `index_hash`-forespørsel på enkeltelement: 4,91 ns/op
- `PtrMphRef::index_hash`-forespørsel med nullkopiert visning: 4,05 ns/op
- `index_batch`-batchforespørsel med vektorer: 3,68 ns/op
- `index_batch`-batchforespørsel med skalarer: 3,78 ns/op (1,03 ganger raskere)
