## Prestasie-evaluering

Die toetsomgewing is Apple M2 Max, met die `bench`-konfigurasiebestand (geoptimeer wanneer volledige skakeling aangeskakel is) vir werklike meting; vir alle paaie is die deterministiese resultaatvalidasie met ooreenstemmende vingerafdrukke bevestig.

- Ruimtebeslag: 6.48 bits/entry (ongeveer 9.88 keer kleiner as die oorspronklike 64-bis-heelgetal)
- `from_sorted`-vektorkodeerding: 2.41 ns/item
- `from_sorted`-skalarkodeerding: 2.41 ns/item
- `get`-ewekansige punt-leesoperasie: 17.73 ns/op
- `get_batch`-baasleesoperasie: 20.00 ns/op
- `next_geq`-opvolgsoektog: 50.11 ns/op
- `iter`-sekwensiële iterasie: 1.51 ns/item
