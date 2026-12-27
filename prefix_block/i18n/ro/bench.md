## Evaluarea performanței

Mediul de evaluare este Apple M2 Max, testat cu fișierul de configurare `bench` (optimizare activă pentru legarea completă); toate căile au trecut verificarea deterministă, cu amprente identice.

- Dimensiunea originală a eșantionului: 427563 B, dimensiunea după codificare: 137305 B (raport de compresie 3,11)
- Timp de construcție `build`: 33,29 ns/entry
- Timp de căutare punctuală `get`: 556,38 ns/op
- Timp de localizare `seek`: 678,30 ns/op
- Timp de parcurgere secvențială `iter`: 35,10 ns/entry
- `common_prefix_len` cale vectorială: 21,62 ns/op
- `common_prefix_len` cale scalară: 151,20 ns/op (accelerare 6,99)
