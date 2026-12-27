## Prestatie-evaluatie

De evaluatieomgeving is Apple M2 Max, met het `bench`-configuratiebestand (geoptimaliseerd bij inschakeling van volledige koppeling) voor daadwerkelijke metingen. Een monster van tweehonderdduizend sleutels doorliep volledige bijectie- en vector/scalar-consistentiecontroles.

- Ruimtegebruik: 2,662 bits/sleutel
- Bouwtijd: 15,79 ms
- `index_hash`-query op één punt: 4,91 ns/op
- `PtrMphRef::index_hash`-query met zero-copy-weergave: 4,05 ns/op
- `index_batch`-batchquery met vectoren: 3,68 ns/op
- `index_batch`-batchquery met scalairen: 3,78 ns/op (versnelling 1,03×)
