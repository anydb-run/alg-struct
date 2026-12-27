## Teljesítmény-elemzés

A tesztkörnyezet Apple M2 Max; a `bench` konfigurációs fájl használataval (teljes linkelésnél optimalizálva) mérve, a 200 000 kulcsos minta átesett a teljes bijekció- és vektor/szkalár konzisztenciaellenőrzésen.

- Memóriafoglalás: 2,662 bits/kulcs
- Létrehozási idő: 15,79 ms
- `index_hash` szemponthozzáférés: 4,91 ns/op
- `PtrMphRef::index_hash` másolás nélküli nézetkeresés: 4,05 ns/op
- `index_batch` vektoros tömeges lekérdezés: 3,68 ns/op
- `index_batch` szkaláris tömeges lekérdezés: 3,78 ns/op (1,03-szoros gyorsulás)
