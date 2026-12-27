## Vlerësimi i performancës

Mjedhi i vlerësimit është Apple M2 Max, matje reale me skedarin e konfigurimit `bench` (optimizuar kur lidhja e plotë është e aktivizuar); të gjitha rrugët kalojnë verifikimin deterministik me gjurmë gishti të identike.

- Byte origjinale të mostrës: 427563 B, byte pas kodimit: 137305 B (raport kompresimi 3.11 herë)
- `build` kohë ndërtimi: 33.29 ns/entry
- `get` kohë kërkimi pikësor: 556.38 ns/op
- `seek` kohë lokalizimi: 678.30 ns/op
- `iter` kohë kalimi të mëpasëm: 35.10 ns/entry
- `common_prefix_len` rruga vektoriale: 21.62 ns/op
- `common_prefix_len` rruga skalare: 151.20 ns/op (shpejtësim 6.99 herë)
