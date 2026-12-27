## Prestandatestning

Testmiljön är Apple M2 Max med `bench`-konfigurationen (optimerad vid fullständig länkning) i praktiska mätningar. Ett prov på 200 000 nycklar har validerats genom fullständig bijektivitet samt vektor-/skalärkonsistens.

- Minnesanvändning: 2,662 bitar/nyckel
- Byggtid: 15,79 ms
- `index_hash`-sökning för enskild post: 4,91 ns/op
- `PtrMphRef::index_hash`-sökning med nollkopieringsvy: 4,05 ns/op
- `index_batch`-vektoriell batchsökning: 3,68 ns/op
- `index_batch`-skalär batchsökning: 3,78 ns/op (1,03 gånger snabbare)
