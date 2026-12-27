## Ytelsesmåling

Måleplattformen er Apple M2 Max. Faktiske målinger utført med `bench`-konfigurasjonsfilen (optimalisert ved full lenking). Alle stier har bestemt verifisering med konsistente fingeravtrykk.

- Opprinnelig antall byte: 427563 B, antall byte etter kodning: 137305 B (komprimeringsforhold 3,11)
- Byggetid for `build`: 33,29 ns/entry
- Tid per spørring for `get`: 556,38 ns/op
- Tid for posisjonering med `seek`: 678,30 ns/op
- Tid per element for sekvensiell gjennomløp med `iter`: 35,10 ns/entry
- `common_prefix_len` vektorsti: 21,62 ns/op
- `common_prefix_len` skalarsti: 151,20 ns/op (6,99 ganger raskere)
