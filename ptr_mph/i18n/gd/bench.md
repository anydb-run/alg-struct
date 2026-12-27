## Deuchainn Coileanaidh

Tha an àrainn deuchainn air Apple M2 Max, le faile-rèitigidh `bench` (air a chur far airson ceangal làn) ann an tomhas practaigeach; chaidh sampall 200,000 eanchair a dhearbhadh tro bhiseach iomalan is cothromachd vector/scalar.

- Rùm a chaidh a chleachdadh: 2.662 bits/eanchair
- Ùine togail: 15.79 ms
- `index_hash` lorg aon-phuing: 4.91 ns/op
- `PtrMphRef::index_hash` lorg seallaidh gun chopa: 4.05 ns/op
- `index_batch` lorg baich vector: 3.68 ns/op
- `index_batch` lorg baich scalar: 3.78 ns/op (luas 1.03×)
