## Prestatie-evaluatie

De evaluatieomgeving is Apple M2 Max, gemeten met het `bench`-configuratiebestand (geoptimaliseerd voor volledige linking). Alle paden zijn consistent geverifieerd via deterministische verificatiefingerprints.

- Oorspronkelijke samplegrootte: 427563 B, na codering: 137305 B (compressieverhouding 3,11×)
- Bouwtijd van `build`: 33,29 ns/entry
- Opvraagtijd van `get`: 556,38 ns/op
- Zoektijd van `seek`: 678,30 ns/op
- Sequentiële doorlooptijd van `iter`: 35,10 ns/entry
- Vectorpad van `common_prefix_len`: 21,62 ns/op
- Scalair pad van `common_prefix_len`: 151,20 ns/op (6,99× sneller)
