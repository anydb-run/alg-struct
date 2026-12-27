## Prestasietesting

Die toetsomgewing is Apple M2 Max, met die `bench`-konfiguasielêer (geoptimeer vir volledige skakeling) in werklike metings; alle paaie het deterministiese validasie met ooreenstemmende vingerafdrukke deurstaan.

- Oorspronklike monsterbytes: 427563 B, gekodeerde bytes: 137305 B (kompressieverhouding 3.11×)
- `build`-bouduur: 33.29 ns/entry
- `get`-puntsoekduur: 556.38 ns/op
- `seek`-posisioneringstyd: 678.30 ns/op
- `iter`-sekwensiële deurloopduur: 35.10 ns/entry
- `common_prefix_len`-vektorpad: 21.62 ns/op
- `common_prefix_len`-skalêre pad: 151.20 ns/op (versnelling 6.99×)
