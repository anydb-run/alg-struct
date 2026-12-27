## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max da, `bench` konfigurazio-fitxategia erabiliz (estekadura osoa aktibatuta optimizazioarekin) neurtua, eta bide guztiek emaitza deterministeen egiaztapen-marka berdinak lortu dituzte.

- Bete-beharrak: 6.48 bits/sarrera (64 biteko jatorrizko zenbaki osoarekin alderatuta, gutxi gorabehera 9.88 aldiz txikiagoa)
- `from_sorted` bektore-kodetzea: 2.41 ns/elementu
- `from_sorted` eskalar-kodetzea: 2.41 ns/elementu
- `get` ausazko puntu bakarreko irakurketa: 17.73 ns/eragiketa
- `get_batch` taldeko irakurketa: 20.00 ns/eragiketa
- `next_geq` ondorengoaren bilaketa: 50.11 ns/eragiketa
- `iter` jarraiko iterazioa: 1.51 ns/elementu
