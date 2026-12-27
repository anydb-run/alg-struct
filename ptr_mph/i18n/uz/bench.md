## Samaradorlik baholashi

Sinov muhiti — Apple M2 Max, `bench` konfiguratsiya fayli (to'liq bog'lash yoqilganda optimallashtirilgan) asosida amaliy o'lchangan. 200 000 kalit namunasi to'liq bijeksiya hamda vektor/skalyar moslik tekshiruvlaridan o'tdi.

- Xotira bandligi: 2.662 bit/kalit
- Qurilish vaqti: 15.79 ms
- `index_hash` yagona nuqta so'rovi: 4.91 ns/op
- `PtrMphRef::index_hash` nol nusxalash ko'rinish so'rovi: 4.05 ns/op
- `index_batch` vektor partiyali so'rovi: 3.68 ns/op
- `index_batch` skalyar partiyali so'rovi: 3.78 ns/op（1.03 barobar tezlashtirish）
