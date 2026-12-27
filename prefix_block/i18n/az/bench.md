## Performans qiymətləndirməsi

Qiymətləndirmə Apple M2 Max mühitində aparılıb, `bench` konfiqurasiya faylı (tam əlaqə quranda optimallaşdırılmış) istifadə edilməklə real sınaq keçirilib; bütün yollar deterministik yoxlama barmaqlıqlarına görə uyğun gəlir.

- İlkin nümunənin bayt sayı: 427563 B, kodlaşdırıldıqdan sonra bayt sayı: 137305 B (sıxılma nisbəti 3.11 dəfə)
- `build` quruluşu üçün sərf olunan vaxt: 33.29 ns/entry
- `get` nöqtəli axtarış üçün sərf olunan vaxt: 556.38 ns/op
- `seek` mövqe müəyyənləşdirməsi üçün sərf olunan vaxt: 678.30 ns/op
- `iter` ardıcıl keçid üçün sərf olunan vaxt: 35.10 ns/entry
- `common_prefix_len` vektor yolu: 21.62 ns/op
- `common_prefix_len` skalyar yolu: 151.20 ns/op (6.99 dəfə sürətləndirilmiş)
