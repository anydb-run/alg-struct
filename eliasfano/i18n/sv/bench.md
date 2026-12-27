## Prestandatestning

Testmiljön är Apple M2 Max. Mätningar utförda med konfigurationsfilen `bench` (optimerad vid fullständig länkning); alla sökvägar verifierades genom att deterministiska resultats fingeravtryck stämde överens.

- Minnesanvändning: 6,48 bitar/post (ca 9,88 gånger mindre än 64-bitars råa heltal)
- Vektorkodning med `from_sorted`: 2,41 ns/post
- Skalärkodning med `from_sorted`: 2,41 ns/post
- Slumpmässig enstaka läsning med `get`: 17,73 ns/op
- Batchläsning med `get_batch`: 20,00 ns/op
- Sökning av efterföljare med `next_geq`: 50,11 ns/op
- Sekventiell iteration med `iter`: 1,51 ns/post
