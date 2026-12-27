## Vlerësimi i performancës

Mjedisi i vlerësimit është Apple M2 Max, duke përdorur skedarin e konfigurimit `bench` (i optimizuar kur aktivizohet lidhja e plotë); të gjitha rrugët kanë kaluar verifikimin e rezultateve deterministe me gjurmë të identike.

- Përdorimi i hapësirës: 6.48 bits/entry (rreth 9.88 herë më i vogël krahasuar me numrin e plotë fillestar 64-bitësh)
- Kodimi vektorial `from_sorted`: 2.41 ns/item
- Kodimi skalar `from_sorted`: 2.41 ns/item
- Leximi i rastësishëm i një pike `get`: 17.73 ns/op
- Leximi në grupe `get_batch`: 20.00 ns/op
- Kërkimi i pasuesit `next_geq`: 50.11 ns/op
- Iterimi sekuencial `iter`: 1.51 ns/item
