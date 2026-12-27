## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max da; `bench` konfigurazio-fitxategia erabiliz (esteka-denbora osoko optimizazioa aktibatuta) neurtu da, eta berrehun mila giltzako laginak bijekzio osoaren eta bektore/eskalar koherentziaren egiaztapenak gainditu ditu.

- Espazio-kontsumoa: 2.662 bits/giltza
- Eraikuntza-denbora: 15.79 ms
- `index_hash` puntu bakarreko kontsulta: 4.91 ns/op
- `PtrMphRef::index_hash` zero-kopiarik gabeko bista-kontsulta: 4.05 ns/op
- `index_batch` bektorezko lote-kontsulta: 3.68 ns/op
- `index_batch` eskalarrezko lote-kontsulta: 3.78 ns/op (1.03 aldiz azkarragoa)
