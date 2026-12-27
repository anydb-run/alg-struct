## Afkastamatsmát

Mátunin fór fram á Apple M2 Max, mæld með `bench`-stillingarskránni (bætur virkjar þegar fullt tenging er kveikt), og öll slóðin staðfestust með samsvarandi ákveðnum staðfestingarfingerprintum.

- Upprunaleg sýnistærð: 427563 B, stærð eftir kóðun: 137305 B (þjöppun: 3.11 sinnum)
- `build`-byggingartími: 33.29 ns/entry
- `get`-leitar-tími: 556.38 ns/op
- `seek`-leitar-tími: 678.30 ns/op
- `iter`-lögunartími: 35.10 ns/entry
- `common_prefix_len`-vektorleið: 21.62 ns/op
- `common_prefix_len`-skalarleið: 151.20 ns/op (6.99 sinnum hraðari)
