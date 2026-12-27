## Leistungstest

Testumgebung: Apple M2 Max. Die Messungen erfolgten mit der `bench`-Konfigurationsdatei (Optimierung bei vollständiger Verknüpfung). Alle Pfade weisen identische deterministische Prüfsummen auf.

- Rohdaten: 427563 B, kodiert: 137305 B (Kompressionsverhältnis 3,11-fach)
- `build` Buildzeit: 33,29 ns/entry
- `get` Einzelabfrage: 556,38 ns/op
- `seek` Positionsbestimmung: 678,30 ns/op
- `iter` sequentielle Iteration: 35,10 ns/entry
- `common_prefix_len` Vektorpfad: 21,62 ns/op
- `common_prefix_len` Skalarpfad: 151,20 ns/op (Beschleunigung 6,99-fach)
