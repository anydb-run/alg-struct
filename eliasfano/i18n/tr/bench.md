## Performans Değerlendirmesi

Değerlendirme ortamı Apple M2 Max'tır; `bench` yapılandırma dosyası (tam bağlantı etkinleştirildiğinde optimizasyon) kullanılarak ölçülmüştür. Tüm yollar, deterministik sonuç doğrulama parmak izi tutarlılığından geçmiştir.

- Alan kullanımı: 6.48 bit/giriş (64 bitlik ham tamsayıya kıyasla yaklaşık 9.88 kat küçülme)
- `from_sorted` vektör kodlaması: 2.41 ns/öğe
- `from_sorted` skaler kodlaması: 2.41 ns/öğe
- `get` rastgele tek nokta okuma: 17.73 ns/işlem
- `get_batch` toplu okuma: 20.00 ns/işlem
- `next_geq` sonrakini bulma: 50.11 ns/işlem
- `iter` sıralı yineleme: 1.51 ns/öğe
