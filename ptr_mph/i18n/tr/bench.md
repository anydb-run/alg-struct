## Performans Değerlendirmesi

Değerlendirme ortamı Apple M2 Max'tır; `bench` yapılandırma dosyası (tam bağlantı etkinleştirildiğinde optimizasyon) ile ölçülmüştür. İki yüz bin anahtarlık örnek, tam biyeksiyon ve vektör/skaler tutarlılık doğrulamalarından geçmiştir.

- Alan kullanımı: 2.662 bit/anahtar
- Oluşturma süresi: 15.79 ms
- `index_hash` tekil sorgu: 4.91 ns/op
- `PtrMphRef::index_hash` kopyasız görünüm sorgusu: 4.05 ns/op
- `index_batch` vektör toplu sorgusu: 3.68 ns/op
- `index_batch` skaler toplu sorgusu: 3.78 ns/op (1.03 kat hızlanma)
