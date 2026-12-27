## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max, naudojant `bench` konfigūracijos failą (optimizuota pilnojo susiejimo režimu); atlikti faktiniai matavimai, visais maršrutais deterministinių patikros įspaudų atitiktis patvirtinta.

- Pradinio pavyzdžio dydis: 427563 B, po kodavimo: 137305 B (suspaudimo santykis – 3,11 karto)
- `build` kūrimo trukmė: 33,29 ns/entry
- `get` taškinės paieškos trukmė: 556,38 ns/op
- `seek` pozicionavimo trukmė: 678,30 ns/op
- `iter` nuoseklaus skaitymo trukmė: 35,10 ns/entry
- `common_prefix_len` vektorinis kelias: 21,62 ns/op
- `common_prefix_len` skaliarinis kelias: 151,20 ns/op (pagreitinimas – 6,99 karto)
