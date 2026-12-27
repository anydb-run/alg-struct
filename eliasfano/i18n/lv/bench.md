## Veiktspējas novērtējums

Novērtējuma vide ir Apple M2 Max, izmantojot `bench` konfigurācijas failu (ar pilnas saites iespējošanu optimizācijai) faktiskajos testos; visiem ceļiem ir veikta noteiktības rezultātu pārbaude ar identiskiem parakstiem.

- Vietas patēriņš: 6,48 biti/ierakstam (aptuveni 9,88 reizes mazāk salīdzinājumā ar sākotnējo 64 bitu veselo skaitli)
- `from_sorted` vektoru kodēšana: 2,41 ns/objektam
- `from_sorted` skalāru kodēšana: 2,41 ns/objektam
- `get` nejauša viena elementa lasīšana: 17,73 ns/operācijai
- `get_batch` masveida lasīšana: 20,00 ns/operācijai
- `next_geq` sekotāja meklēšana: 50,11 ns/operācijai
- `iter` secīga iterācija: 1,51 ns/objektam
