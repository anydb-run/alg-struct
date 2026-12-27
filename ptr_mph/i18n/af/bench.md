## Prestasietoetsing

Die toetsomgewing is Apple M2 Max, met die `bench`-konfigurasie (geoptimeer wanneer volledige skakeling aangeskakel is) vir werklike meting; ’n steekproef van tweehonderdduisend sleutels het die volledige biëksie- en vektor-/skalêre-konsekwentheidskontroles deurstaan.

- Ruimtebeslag: 2.662 bits/sleutel
- Konstruksietyd: 15.79 ms
- `index_hash`-enkeelpuntnavraag: 4.91 ns/op
- `PtrMphRef::index_hash`-nuloorkopie-aansig-navraag: 4.05 ns/op
- `index_batch`-vektorbulknavraag: 3.68 ns/op
- `index_batch`-skalêre-bulknavraag: 3.78 ns/op (1.03× versnelling)
