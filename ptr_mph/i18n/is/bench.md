## Árangsmetun

Prófunarmistillinn er Apple M2 Max, mælt í raun með `bench` stilluskrá (hægt við fulla tengingu); sýni af 200.000 lyklum leysti fullkominni tvíliðri og vektor/skálavirkja samræmisprófun.

- Plássnotkun: 2,662 bítir/lykill
- Byggingartími: 15,79 ms
- `index_hash` einstakaleit: 4,91 ns/op
- `PtrMphRef::index_hash` sjónarleit án afritunar: 4,05 ns/op
- `index_batch` vektorfjöldaleit: 3,68 ns/op
- `index_batch` skálafjöldaleit: 3,78 ns/op (1,03 sinnum hraðari)
