## Leistungsbewertung

Die Testumgebung ist ein Apple M2 Max. Gemessen wurde mit der `bench`-Konfiguration (optimiert bei aktiviertem vollständigen Linken). Alle Pfade wurden anhand der Fingerabdruck-Übereinstimmung der deterministischen Ergebnisse validiert.

- Speicheraufwand: 6,48 bits/Eintrag (um ca. das 9,88-Fache geringer als die ursprüngliche 64-Bit-Ganzzahl)
- `from_sorted` Vektorcodierung: 2,41 ns/item
- `from_sorted` Skalarcodierung: 2,41 ns/item
- `get` zufälliger Einzelzugriff: 17,73 ns/op
- `get_batch` Batch-Lesezugriff: 20,00 ns/op
- `next_geq` Nachfolgersuche: 50,11 ns/op
- `iter` sequentielle Iteration: 1,51 ns/item
