## Ocjena performansi

Okruženje za ocjenu: Apple M2 Max. Izmjereno uz konfiguracijsku datoteku `bench` (optimizacija uz uključeno puno povezivanje), svi putovi provjereni su na konzistentnost determinističkog otiska rezultata.

- Zauzetost prostora: 6.48 bits/entry (oko 9.88× manje u odnosu na sirove 64-bitne cijele brojeve)
- `from_sorted` vektorsko kodiranje: 2.41 ns/item
- `from_sorted` skalarno kodiranje: 2.41 ns/item
- `get` nasumično jednotočkovo čitanje: 17.73 ns/op
- `get_batch` blok čitanje: 20.00 ns/op
- `next_geq` potraga za sljedećim: 50.11 ns/op
- `iter` uzastopna iteracija: 1.51 ns/item
