## Leistungsbewertung

Die Testumgebung ist ein Apple M2 Max. Gemessen wurde mit der `bench`-Konfiguration (optimiert für vollständige Verknüpfung); eine Stichprobe von 200.000 Schlüsseln bestand die vollständige Bijektions- und Vektor-/Skalar-Konsistenzprüfung.

- Speicherbedarf: 2.662 bits/key
- Bauzeit: 15,79 ms
- `index_hash`-Punktabfrage: 4,91 ns/op
- `PtrMphRef::index_hash` Zero-Copy-View-Abfrage: 4,05 ns/op
- `index_batch` Vektor-Batch-Abfrage: 3,68 ns/op
- `index_batch` Skalar-Batch-Abfrage: 3,78 ns/op (um das 1,03-Fache beschleunigt)
