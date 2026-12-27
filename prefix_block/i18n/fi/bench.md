## Suorituskykytestaus

Testausympäristönä oli Apple M2 Max, jossa käytettiin `bench`-määritystiedostoa (optimointi täydellisen linkkauksen kanssa), ja kaikkien polkujen deterministinen tarkistus tuotti saman tunnusluvun.

- Alkuperäisen näytteen koko: 427563 B, koodattu näyte: 137305 B (pakkaussuhde 3,11-kertainen)
- `build`-rakennuksen kesto: 33.29 ns/entry
- `get`-pisteeshon kesto: 556.38 ns/op
- `seek`-sijoituksen kesto: 678.30 ns/op
- `iter`-järjestysmukaisen läpikäynnin kesto: 35.10 ns/entry
- `common_prefix_len` vektoripolku: 21.62 ns/op
- `common_prefix_len` skaalapolku: 151.20 ns/op (6,99-kertainen nopeutus)
