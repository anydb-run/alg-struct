## Evaluarea performanței

Mediul de evaluare este Apple M2 Max, testat cu fișierul de configurare `bench` (optimizat pentru legarea completă); eșantionul de 200.000 de chei a trecut verificările de bijectivitate completă și de consistență vectorială/scalară.

- Utilizare spațiu: 2.662 biți/cheie
- Timp de construcție: 15.79 ms
- `index_hash` căutare unică: 4.91 ns/op
- `PtrMphRef::index_hash` căutare prin vizualizare fără copiere: 4.05 ns/op
- `index_batch` căutare în lot vectorială: 3.68 ns/op
- `index_batch` căutare în lot scalară: 3.78 ns/op (accelerare de 1.03 ori)
