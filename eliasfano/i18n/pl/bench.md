## Benchmark wydajności

Środowisko testowe to Apple M2 Max; pomiar wykonano z profilem `bench` (optymalizacja przy włączonym pełnym powiązywaniu), a wszystkie ścieżki są zgodne z sumą kontrolną wyniku deterministycznego.

- Zajętość pamięci: 6,48 bitów/wpis (ok. 9,88× mniej w porównaniu z oryginalną liczbą całkowitą 64-bitową)
- `from_sorted` kodowanie wektorowe: 2,41 ns/wpis
- `from_sorted` kodowanie skalarne: 2,41 ns/wpis
- `get` losowe odczytanie pojedynczego wpisu: 17,73 ns/op
- `get_batch` odczyt partiami: 20,00 ns/op
- `next_geq` wyszukiwanie następnika: 50,11 ns/op
- `iter` iteracja sekwencyjna: 1,51 ns/wpis
