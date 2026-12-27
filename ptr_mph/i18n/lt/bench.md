## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max; naudojant `bench` konfigūracijos failą (su optimizacija, kai įjungtas visiškas susiejimas) atlikti praktiniai matavimai – dviejų šimtų tūkstančių klavišų imtis praėjo visiško abipusiškumo bei vektorinės/skalarinės nuoseklumo patikras.

- Užimama vieta: 2.662 bits/key
- Sukūrimo trukmė: 15.79 ms
- `index_hash` vieno elemento užklausa: 4.91 ns/op
- `PtrMphRef::index_hash` nulinio kopijavimo peržiūros užklausa: 4.05 ns/op
- `index_batch` vektorinė partinė užklausa: 3.68 ns/op
- `index_batch` skalarinė partinė užklausa: 3.78 ns/op (pagreitinimas 1.03 karto)
