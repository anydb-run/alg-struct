## Avaluació de rendiment

L'entorn d'avaluació és un Apple M2 Max; s'han realitzat proves amb el fitxer de configuració `bench` (optimització activada per a enllaç complet), i totes les rutes han superat la validació determinista amb empremtes digitals coincidents.

- Bytes de la mostra original: 427563 B, bytes després de la codificació: 137305 B (taxa de compressió de 3,11 vegades)
- Temps de construcció amb `build`: 33,29 ns/entry
- Temps de cerca puntual amb `get`: 556,38 ns/op
- Temps de localització amb `seek`: 678,30 ns/op
- Temps de recorregut seqüencial amb `iter`: 35,10 ns/entry
- `common_prefix_len` en ruta vectorial: 21,62 ns/op
- `common_prefix_len` en ruta escalar: 151,20 ns/op (acceleració de 6,99 vegades)
