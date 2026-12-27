## Procjena performansi

Okruženje za procjenu: Apple M2 Max, testirano s konfiguracijskom datotekom `bench` (optimizacija pri uključivanju potpunog povezivanja). Svi su putovi prošli determinističku provjeru s identičnim otiskom.

- Bajtovi izvornog uzorka: 427563 B, bajtova nakon kodiranja: 137305 B (omjer kompresije 3,11×)
- Vrijeme izgradnje (`build`): 33.29 ns/entry
- Vrijeme pojedinačnog pretraživanja (`get`): 556.38 ns/op
- Vrijeme lociranja (`seek`): 678.30 ns/op
- Vrijeme redoslijednog prolaska (`iter`): 35.10 ns/entry
- Vektorski put `common_prefix_len`: 21.62 ns/op
- Skalarni put `common_prefix_len`: 151.20 ns/op (ubrzanje 6,99×)
