## Procjena performansi

Okruženje za procjenu bio je Apple M2 Max, a mjerenje je provedeno pomoću konfiguracijske datoteke `bench` (uz uključenu optimizaciju pri potpunom povezivanju); uzorak od dvjesto tisuća ključeva prošao je provjeru potpune bijekcije i konzistentnosti vektora i skalara.

- Zauzeće prostora: 2.662 bits/key
- Vrijeme izgradnje: 15.79 ms
- Upit na pojedinačnoj točki `index_hash`: 4.91 ns/op
- Upit kroz prikaz bez kopiranja `PtrMphRef::index_hash`: 4.05 ns/op
- Vektorski skupni upit `index_batch`: 3.68 ns/op
- Skalarni skupni upit `index_batch`: 3.78 ns/op (ubrzanje 1.03 puta)
