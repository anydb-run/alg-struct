## Veiktspējas novērtējums

Novērtēšana veikta Apple M2 Max vidē, izmantojot `bench` konfigurācijas failu (optimizācija, kad ieslēgta pilnā saistīšana); divsimt tūkstošu atslēgu paraugs pārgājis caur pilno bijektivitātes un vektoru/scalāru saskaņas pārbaudi.

- Atmiņas patēriņš: 2.662 bits/key
- Izveides laiks: 15.79 ms
- `index_hash` viena punkta vaicājums: 4.91 ns/op
- `PtrMphRef::index_hash` bez kopēšanas skatījuma vaicājums: 4.05 ns/op
- `index_batch` vektoru masveida vaicājums: 3.68 ns/op
- `index_batch` skalāru masveida vaicājums: 3.78 ns/op (paātrinājums 1.03 reizes)
