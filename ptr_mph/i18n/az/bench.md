## Performans qiymətləndirməsi

Qiymətləndirmə Apple M2 Max sistemində aparılıb, `bench` konfiqurasiya faylından (bütün linklər aktivləşdirildikdə optimallaşdırılmış) istifadə edilməklə real sınaq keçirilib; iki yüz min açarlı nümunə tam bijeksiya və vektor/skalyar uyğunluq yoxlamalarından uğurla keçib.

- Yer tutma: 2.662 bits/açar
- Qurma müddəti: 15.79 ms
- `index_hash` tək nöqtəli sorğu: 4.91 ns/op
- `PtrMphRef::index_hash` sıfır köçürməli görünüş sorğusu: 4.05 ns/op
- `index_batch` vektorlu toplu sorğu: 3.68 ns/op
- `index_batch` skalyar toplu sorğu: 3.78 ns/op (1.03 dəfə sürətləndirilmiş)
