## Ishlash samaradorligi baholash

Baholash muhiti Apple M2 Max, `bench` konfiguratsiya fayli (to'liq bog'lash yoqilganda optimallashtirilgan) asosida amalda o'lchandi, barcha yo'llar deterministik tekshiruv imzosi bo'yicha mos keldi.

- Asl namunaning baytlari: 427563 B, kodlangan baytlar: 137305 B (siqish nisbati 3.11 baravar)
- `build` qurish vaqti: 33.29 ns/entry
- `get` nuqtaviy qidiruv vaqti: 556.38 ns/op
- `seek` manzilni aniqlash vaqti: 678.30 ns/op
- `iter` ketma-ket yurish vaqti: 35.10 ns/entry
- `common_prefix_len` vektor yo'li: 21.62 ns/op
- `common_prefix_len` skalyar yo'li: 151.20 ns/op (6.99 baravar tezlashtirildi)
