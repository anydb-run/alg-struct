## Avaluació del rendiment

El medi d'avaluació és un Apple M2 Max. S'ha utilitzat el fitxer de configuració `bench` (amb optimització d'enllaç complet habilitada) per a les mesures reals: una mostra de 200.000 claus ha superat la validació de coherència bijectiva completa i la coherència vectorial/esalar.

- Espai ocupat: 2,662 bits/clau
- Temps de construcció: 15,79 ms
- `index_hash` consulta puntual: 4,91 ns/op
- `PtrMphRef::index_hash` consulta de vista sense còpia: 4,05 ns/op
- `index_batch` consulta per lots vectorial: 3,68 ns/op
- `index_batch` consulta per lots escalar: 3,78 ns/op (acceleració de 1,03 vegades)
