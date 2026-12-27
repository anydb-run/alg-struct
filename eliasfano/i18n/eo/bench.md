## Rendimentaj testoj

La testmedio estas Apple M2 Max, kun la `bench`-agordfajlo (optimizita kiam plena ligado estas ŝaltita); ĉiuj vojoj superis la determinisman kontrolon per kongruaj fingrospuroj.

- Spaca okupo: 6.48 bitoj/ero (proksimume 9.88-obla malpligrandigo kompare kun la originalaj 64-bitaj entjeroj)
- `from_sorted` vektora kodado: 2.41 ns/ero
- `from_sorted` skalara kodado: 2.41 ns/ero
- `get` hazarda unuopa legado: 17.73 ns/op
- `get_batch` grupa legado: 20.00 ns/op
- `next_geq` serĉo de sekva elemento: 50.11 ns/op
- `iter` sekvencia iteracio: 1.51 ns/ero
