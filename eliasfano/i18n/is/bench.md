## Afköstummat

Prófunarumhverfið er Apple M2 Max, mælingar framdar með `bench`-stillingarskrá (bætur virkjuð þegar öll tengi eru virkjuð), allar leiðir hafa staðist ákvarðanlegrar niðurstaðaskýfingar og fingurfjör samsvara.

- Geimnotkun: 6.48 bits/entry (um 9.88-föld minnkun miðað við upprunalega 64-bita heiltölu)
- `from_sorted` vektorinnkóðun: 2.41 ns/item
- `from_sorted` stakinnkóðun: 2.41 ns/item
- `get` slembilegur einpunktalestur: 17.73 ns/op
- `get_batch` hóplestur: 20.00 ns/op
- `next_geq` leit að næsta gildi: 50.11 ns/op
- `iter` raðbundin endurtekning: 1.51 ns/item
