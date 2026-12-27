## Samaradorlik baholashi

Baholash muhiti Apple M2 Max; `bench` konfiguratordan foydalanib (to‘liq ulanishda optimallashtirilgan) amaliy sinovlar o‘tkazildi, barcha yo‘llar deterministik natijalar tekshiruvidan o‘tib, fingerprint mosligi tasdiqlandi.

- Joy egallashi: 6.48 bit/entry (64 bitli dastlabki butun songa nisbatan taxminan 9.88 baravar kam)
- `from_sorted` vektor kodlashi: 2.41 ns/item
- `from_sorted` skalyar kodlashi: 2.41 ns/item
- `get` tasodifiy yagona nuqtani o‘qish: 17.73 ns/op
- `get_batch` to‘plamli o‘qish: 20.00 ns/op
- `next_geq` keyingi qiymatni qidirish: 50.11 ns/op
- `iter` ketma-ket iteratsiya: 1.51 ns/item
