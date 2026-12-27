## Evaluare de performanță

Mediul de evaluare este Apple M2 Max, măsurători efectuate cu fișierul de configurare `bench` (optimizări la linkare completă); toate căile au fost validate prin compararea sumelor de control ale rezultatelor deterministice.

- Ocupare de spațiu: 6,48 biți/element (reducere de aproximativ 9,88 ori față de întregi bruti de 64 de biți)
- `from_sorted` codare vectorială: 2,41 ns/element
- `from_sorted` codare scalară: 2,41 ns/element
- `get` citire aleatorie punctuală: 17,73 ns/op
- `get_batch` citire în lot: 20,00 ns/op
- `next_geq` căutare succesor: 50,11 ns/op
- `iter` iterare secvențială: 1,51 ns/element
