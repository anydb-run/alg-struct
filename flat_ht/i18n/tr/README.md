# flat_ht

Veritabanı hash birleştirme, hash agregasyonu ve benzersizleştirme operatörleri için vektörlü sondalama düz hash tablosu kütüphanesi; tamamen güvenli Rust uygulaması, `no_std` desteği sunar. [fearless_simd](https://crates.io/crates/fearless_simd) aracılığıyla tek seferde 16 kontrol baytını paralel eşleştirir; 7 bit parmak izi ve %87,5 maksimum doluluk oranıyla önbellek isabet yoğunluğunu artırır.

## Özellikler

- 16 slotlu vektör kontrol grubu: `match_byte` kontrol baytlarını paralel filtreler; tek bir önbellek satırı okumasıyla geçersiz sondalamaların büyük bölümünü eler
- `FlatMultiMap`: Dahili gömülü satır zincir listesi; farklı hash slotlarına göre yükü izler, tekrarlayan anahtar sapması anlamsız genişletmeyi tetiklemez, 32 bit indeks sınırını aşan durumlarda açık hata döndürür
- `FlatGroupTable`: Hash agregasyonu ve benzersizleştirme için ardışık yoğun grup numaraları tahsis eder; anahtar verileri kopyalanmadan harici sütun tabanlı veya bellek havuzu arabelleklerinde kalır
- Sıfır `unsafe` kullanımı; `no_std` ve `alloc` desteği

## Kullanım Örneği

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash birleştirme tarafı için çok değerli eşitleme; tekrarlayan anahtarları ve boş satırları destekler.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash agregasyonu ve benzersizleştirme için ardışık grup numaralı tablo.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Arayüz Açıklamaları

- `FlatMultiMap` ve `ChainIter`: Çok değerli satır zincir listesi hash tablosu ve zincirleme yineleyici; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` metodlarını sunar
- `FlatGroupTable`: Yoğun grup numaralı hash tablosu; `find`, `find_or_insert`, `clear` metodlarını sunar
- `match_byte`: 16 baytlık kontrol grubu vektör eşleştirme fonksiyonu
- `Error`: İndeks aşımı hata enum'ı
