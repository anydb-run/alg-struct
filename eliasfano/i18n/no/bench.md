## Ytelsesmåling

Testmiljøet er Apple M2 Max, målt med `bench`-konfigurasjonsfilen (optimalisert for full lenking), og alle stier har bestått deterministisk resultatverifisering med konsistente fingeravtrykk.

- Minnebruk: 6,48 bit/oppføring (omtrent 9,88 ganger mindre enn de opprinnelige 64-biters heltallene)
- Vektorkoding med `from_sorted`: 2,41 ns/element
- Skalar-koding med `from_sorted`: 2,41 ns/element
- Tilfeldig enkeltlesing med `get`: 17,73 ns/op
- Batchlesing med `get_batch`: 20,00 ns/op
- Søk etter etterfølgende verdi med `next_geq`: 50,11 ns/op
- Sekvensiell iterasjon med `iter`: 1,51 ns/element
