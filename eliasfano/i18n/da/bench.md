## Ydeevne-evaluering

Testmiljøet er Apple M2 Max. Alle tal er målt med `bench`-konfigurationen (optimeret ved fuld linkning), og alle stier har konsistente deterministiske resultatcheckfingre.

- Pladsforbrug: 6,48 bits/element (ca. 9,88 gange mindre end den oprindelige 64-bits-heltal)
- `from_sorted` vektor-kodning: 2,41 ns/element
- `from_sorted` skalar-kodning: 2,41 ns/element
- `get` tilfældig punktadgang: 17,73 ns/op
- `get_batch` batch-læsning: 20,00 ns/op
- `next_geq` succesorsøgning: 50,11 ns/op
- `iter` sekventiel iteration: 1,51 ns/element
