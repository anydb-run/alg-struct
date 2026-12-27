## Præstationsevaluering

Evalueringen blev udført på en Apple M2 Max med `bench`-konfigurationen (optimeret, når fuld linkning er aktiveret). En stikprøve på 200.000 nøgler valideredes gennem komplet bijektivitet samt konsistenskontrol for vektorer og skalarer.

- Pladsforbrug: 2,662 bits/nøgle
- Byggetid: 15,79 ms
- `index_hash` enkeltspørgsmål: 4,91 ns/op
- `PtrMphRef::index_hash` nul-kopi-visningsspørgsmål: 4,05 ns/op
- `index_batch` vektorbatchspørgsmål: 3,68 ns/op
- `index_batch` skalarpatchspørgsmål: 3,78 ns/op (1,03 gange hurtigere)
