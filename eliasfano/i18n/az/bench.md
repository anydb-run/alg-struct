## Performans qiymətləndirməsi

Qiymətləndirmə Apple M2 Max sistemində aparılıb, `bench` konfiqurasiya faylı (tam linkləşmə zamanı optimallaşdırılmış) istifadə edilməklə real ölçmələr aparılmış; bütün yollar deterministik nəticə yoxlanışından keçmiş və parmak izi uyğunluğu təsdiqlənmişdir.

- Yer tutma: 6.48 bits/entry (64 bitlik ilkin tam ədədə nisbətən təxminən 9.88 dəfə az)
- `from_sorted` vektor kodlaşdırması: 2.41 ns/item
- `from_sorted` skalyar kodlaşdırması: 2.41 ns/item
- `get` təsadüfi tək nöqtəli oxuma: 17.73 ns/op
- `get_batch` toplu oxuma: 20.00 ns/op
- `next_geq` sonrakı axtarış: 50.11 ns/op
- `iter` ardıcıl iterasiya: 1.51 ns/item
