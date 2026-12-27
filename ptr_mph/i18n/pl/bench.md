## Testy wydajności

Środowisko testowe: Apple M2 Max. Testy przeprowadzono z plikiem konfiguracyjnym `bench` (optymalizacja przy pełnym linkowaniu). Próbka 200 000 kluczy przeszła pełną weryfikację bijekcji oraz spójności wektorowej i skalarnej.

- Zużycie pamięci: 2,662 b/klucz
- Czas budowy: 15,79 ms
- `index_hash` – pojedyncze zapytanie: 4,91 ns/op
- `PtrMphRef::index_hash` – zapytanie widoku zero-copy: 4,05 ns/op
- `index_batch` – masowe zapytanie wektorowe: 3,68 ns/op
- `index_batch` – masowe zapytanie skalarne: 3,78 ns/op (przyspieszenie 1,03×)
