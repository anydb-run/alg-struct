## Prestasjonsmåling

Måleomgjevnaden var Apple M2 Max, med `bench`-konfigurasjon (optimalisert ved full lenking). Eit utval på 200 000 nøklar gjekk gjennom fullstendig bijeksjons- og konsistenskontroll for vektorar og skalarar.

- Romplassbruk: 2.662 bits/nøkkel
- Byggetid: 15.79 ms
- `index_hash` einpunktsøking: 4.91 ns/op
- `PtrMphRef::index_hash` nullkopivisningssøking: 4.05 ns/op
- `index_batch` vektorbatchsøking: 3.68 ns/op
- `index_batch` skalarbatchsøking: 3.78 ns/op (1.03 gonger raskare)
