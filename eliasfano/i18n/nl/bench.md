## Prestatie-evaluatie

De evaluatieomgeving is Apple M2 Max, gemeten met het `bench`-configuratiebestand (geoptimaliseerd bij inschakeling van volledige linking); alle paden zijn gevalideerd via deterministische resultaten met een consistente vingerafdruk.

- Ruimtegebruik: 6,48 bits/entry (ongeveer 9,88 keer kleiner dan een oorspronkelijk 64-bits geheel getal)
- `from_sorted` vectorcodering: 2,41 ns/item
- `from_sorted` scalaircodering: 2,41 ns/item
- `get` willekeurige eenpuntslezing: 17,73 ns/op
- `get_batch` batchlezing: 20,00 ns/op
- `next_geq` opvolgerzoeken: 50,11 ns/op
- `iter` sequentiële iteratie: 1,51 ns/item
