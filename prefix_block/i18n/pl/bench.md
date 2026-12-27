## Testy wydajności

Środowisko testowe: Apple M2 Max, pomiar wykonano przy użyciu pliku konfiguracyjnego `bench` (optymalizacja z pełnym linkowaniem); wszystkie ścieżki przeszły deterministyczną weryfikację o zgodnych sygnaturach.

- Bajtów oryginalnej próbki: 427563 B, bajtów po zakodowaniu: 137305 B (współczynnik kompresji 3,11×)
- Czas budowy `build`: 33,29 ns/wpis
- Czas wyszukiwania `get`: 556,38 ns/operacja
- Czas pozycjonowania `seek`: 678,30 ns/operacja
- Czas iteracji sekwencyjnej `iter`: 35,10 ns/wpis
- `common_prefix_len` – ścieżka wektorowa: 21,62 ns/operacja
- `common_prefix_len` – ścieżka skalarna: 151,20 ns/operacja (przyspieszenie 6,99×)
