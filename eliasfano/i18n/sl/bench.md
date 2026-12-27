## Meritve zmogljivosti

Meritve so bile izvedene na Apple M2 Max z konfiguracijsko datoteko `bench` (optimizirano za polno povezovanje). Vse poti so prešle preverjanje določenih rezultatov, pri čemer so se prstni odtisi ujeli.

- Prostorska zahtevnost: 6,48 bita/element (približno 9,88-krat manj kot pri izvornem 64-bitnem celom številu)
- `from_sorted` vektorsko kodiranje: 2,41 ns/element
- `from_sorted` skalarno kodiranje: 2,41 ns/element
- `get` naključno branje ene točke: 17,73 ns/operacija
- `get_batch` masovno branje: 20,00 ns/operacija
- `next_geq` iskanje naslednjega: 50,11 ns/operacija
- `iter` zaporedno iteriranje: 1,51 ns/element
