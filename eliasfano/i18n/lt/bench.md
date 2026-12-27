## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max, naudojant `bench` konfigūracijos failą (optimizavimas įjungus visavertį susiejimą). Atlikti realūs matavimai, o visų kelių deterministiniai rezultatai patvirtinti sutampančiais pirmtakais.

- Užimama vieta: 6.48 bits/entry (palyginti su 64 bitų pirminiu sveikuoju skaičiumi – maždaug 9.88 karto mažiau)
- `from_sorted` vektorinė koduotė: 2.41 ns/item
- `from_sorted` skaliarinė koduotė: 2.41 ns/item
- `get` atsitiktinis vieno elemento skaitymas: 17.73 ns/op
- `get_batch` partinis skaitymas: 20.00 ns/op
- `next_geq` sekamojo elemento paieška: 50.11 ns/op
- `iter` nuoseklus iteravimas: 1.51 ns/item
