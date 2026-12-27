## Nirxandina Performansê

Hawîrdora pîvanê Apple M2 Max e; bi pelê mîhengê `bench` (optimîzekirin dema girêdana tevahî vebe) pîvanên rastîn hatin kirin, û nimûneya 200 hezar mifteyan derbas bijeksiyona tevahî û kontrola yekrengiya vektor/scalê bû.

- Rûbera dagirtî: 2.662 bits/key
- Dema avakirinê: 15.79 ms
- Vekolîna yek-xalî ya `index_hash`: 4.91 ns/op
- Vekolîna dîtina bê-kopiya `PtrMphRef::index_hash`: 4.05 ns/op
- Vekolîna komî ya vektorî ya `index_batch`: 3.68 ns/op
- Vekolîna komî ya skalera `index_batch`: 3.78 ns/op (lezkirina 1.03 caran)
