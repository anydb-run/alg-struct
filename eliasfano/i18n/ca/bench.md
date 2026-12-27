## Avaluació de rendiment

L'entorn d'avaluació és un Apple M2 Max, amb proves reals mitjançant el fitxer de configuració `bench` (amb optimitzacions quan s'activa l'enllaç complet); tots els camins han superat la verificació de resultats deterministes, amb empremtes digitals coincidents.

- Consum d'espai: 6.48 bits/entrada (aproximadament 9.88 vegades menys que un enter original de 64 bits)
- Codificació de vectors `from_sorted`: 2.41 ns/element
- Codificació escalar `from_sorted`: 2.41 ns/element
- Lectura aleatòria d'un únic punt `get`: 17.73 ns/op
- Lectura per lots `get_batch`: 20.00 ns/op
- Cerca del successor `next_geq`: 50.11 ns/op
- Iteració seqüencial `iter`: 1.51 ns/element
