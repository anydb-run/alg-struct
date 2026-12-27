## Ydeevnevurdering

Evalueringen udførtes på en Apple M2 Max med `bench`-konfigurationen (optimeret ved fuld linkning). Alle stier har bestemt deterministisk kontrol med konsistente kontrolfingeraftryk.

- Oprindelige samplebytes: 427563 B, bytes efter kodning: 137305 B (komprimeringsforhold 3,11)
- `build`-bygetid: 33,29 ns/entry
- `get`-punktforespørgseltid: 556,38 ns/op
- `seek`-lokaliseringstid: 678,30 ns/op
- `iter`-sekventiel gennemtalingstid: 35,10 ns/entry
- `common_prefix_len` vektorsti: 21,62 ns/op
- `common_prefix_len` skalarsti: 151,20 ns/op (6,99 gange hurtigere)
