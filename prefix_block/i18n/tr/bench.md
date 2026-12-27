## Performans Değerlendirmesi

Değerlendirme ortamı Apple M2 Max'tir; `bench` yapılandırma dosyası (tam bağlantı etkinleştirildiğinde optimizasyon) kullanılarak test edilmiş olup tüm yolların deterministik doğrulama parmak izi tutarlılığı sağlanmıştır.

- Orijinal örnek bayt: 427563 B, kodlanmış bayt: 137305 B (sıkıştırma oranı 3.11 kat)
- `build` derleme süresi: 33.29 ns/girdi
- `get` nokta sorgu süresi: 556.38 ns/işlem
- `seek` konumlandırma süresi: 678.30 ns/işlem
- `iter` sıralı tarama süresi: 35.10 ns/girdi
- `common_prefix_len` vektör yolu: 21.62 ns/işlem
- `common_prefix_len` skaler yolu: 151.20 ns/işlem (6.99 kat hızlandırma)
