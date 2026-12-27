## Suorituskykyarvio

Arviointiympäristönä käytettiin Apple M2 Max -suoritinta ja `bench`-määritystiedostoa (optimointi täydellisen linkkauksen ollessa käytössä). Kaikki polut validoitiin determinististen tulosten tarkistussummien perusteella, ja ne olivat yhdenmukaisia.

- Tilankäyttö: 6.48 bittiä/alkio (noin 9,88-kertainen pienennys suhteessa alkuperäiseen 64-bittiseen kokonaislukuun)
- `from_sorted` -vektorikoodaus: 2.41 ns/alkio
- `from_sorted` -skaalakoodaus: 2.41 ns/alkio
- `get`-satunnainen yksittäisluku: 17.73 ns/op
- `get_batch`-eräluku: 20.00 ns/op
- `next_geq`-seuraavaan arvoon haku: 50.11 ns/op
- `iter`-järjestysiterointi: 1.51 ns/alkio
