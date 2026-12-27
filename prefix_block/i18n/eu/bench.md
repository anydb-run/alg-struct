## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max da; `bench` konfigurazio-fitxategia erabiliz (estekadura osoa aktibatuta optimizazioarekin) neurtu da, eta bide guztiek egiaztapen deterministaren identitate-zimarrak bat dituzte.

- Jatorrizko laginaren byteak: 427563 B, kodeatutako byteak: 137305 B (3.11 aldiko konpresio-tasa)
- `build` eraikuntzaren iraupena: 33.29 ns/entry
- `get` puntu-bilaketaren iraupena: 556.38 ns/op
- `seek` kokapenaren iraupena: 678.30 ns/op
- `iter` ibilaldi ordenatuaren iraupena: 35.10 ns/entry
- `common_prefix_len` bektore-bidea: 21.62 ns/op
- `common_prefix_len` eskalar-bidea: 151.20 ns/op (6.99 aldiko azelerazioa)
