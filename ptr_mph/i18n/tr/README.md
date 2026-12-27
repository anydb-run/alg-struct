# ptr_mph

Statik benzersiz anahtar kümeleri için PtrHash minimum mükemmel hash kütüphanesi; `no_std` ve sıfır kopyalama ödünç alma görünümlerini destekler, taşma yeniden eşlemeyi [eliasfano](https://crates.io/crates/eliasfano) ile sıkıştırır, bayt anahtar hash'ini [ihash](https://crates.io/crates/ihash) aracılığıyla sağlar ve toplu hash karışımını ile yönlendirme değer hesabını [fearless_simd](https://crates.io/crates/fearless_simd) ile hızlandırır.

Sözlük dizini, statik yönlendirme tablosu, salt okunur anahtar-değer görüntüsü gibi düşük bellek kullanımı ve sabit zamanlı konumlama arayan senaryolarda uygundur.

${ ./bench.md }

## Özellikler

- Sabit genişlikli yönlendirme değerleri ve 60/30 eğimli kovalama stratejisi kullanılır; büyük kovalara öncelikli yerleştirme yapılır ve sınırlı kukuma atımı ile birlikte uygulanır
- Taşma yuvaları [eliasfano](https://crates.io/crates/eliasfano) ile monoton azalmayan diziler olarak kodlanır, sıfır kopyalama ödünç alma sorgulamasını destekler
- Derleme aşamasında yinelenen hash'leri algılayıp girişi reddeder, sessiz çakışmaları önler
- Seri biçimi büyü sayı ve sürüm doğrulaması içerir; çözme aşamasında başlık alanları, uzunluk sınırları ve yeniden eşleme değer aralığı katı şekilde doğrulanır
- `PtrMphRef` ile serileştirilmiş baytları doğrudan ödünç alır, ek bellek tahsisi ve hizalama gerektirmez
- Tamamen güvenli Rust uygulaması, sıfır `unsafe`

## Kullanım Örnekleri

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Statik dize anahtar kümesine dayanarak minimum mükemmel hash tablosu oluşturur.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Her anahtarın 0..len aralığındaki yuvaya benzersiz biçimde eşlendiğini doğrular.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD toplu karışımıyla indeks sorgulaması yapar.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Serileştirilmiş baytlardan doğrudan sıfır kopyalama görünümü oluşturur.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Arayüz Açıklaması

- `PtrMph`: Alt katman depolamaya sahip minimum mükemmel hash tablosu; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` sağlar
- `PtrMphRef`: Serileştirilmiş baytlara veya `PtrMph`'ye dayanan sıfır kopyalama salt okunur görünüm; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` sağlar
- `Error`: Oluşturma ve çözümleme başarısız olduğunda döndürülen hata sayacı; `Display` ve `core::error::Error` uygular
