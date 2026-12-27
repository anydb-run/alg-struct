# eliasfano

Monotonik azalmayan `u64` dizileri için kompakt bir Elias-Fano kodlama-çözme kütüphanesi; `no_std` ve sıfır kopyalama borçlu görünümleri destekler, toplu yüksek-düşük bit ayrımını ve yeniden birleştirme işlemini [fearless_simd](https://crates.io/crates/fearless_simd) ile hızlandırır.

SST blok ofset dizinleri, ters diziler gibi alan duyarlı sıralı tamsayı dizisi senaryoları için uygundur.

${ ./bench.md }

## Özellikler

- Bit-kompakt alt bit dizisi ile birim kodlamalı üst bit haritası birleşik depolama; alan, bilgi kuram alt sınırına yakındır
- Düzenli aralıklarla örneklenen `select1` dizinleri, sabit süreli rastgele okuma ve hızlı ardıl sorgulama desteği sağlar
- Seri biçim, sihirli sayı ve sürüm doğrulaması içerir; çözümleme aşamasında uzunluk, dolgusal bitler, örnek dizinleri, taşma sınırları ve monotonluk katı biçimde doğrulanır
- `EliasFanoRef`, serilenmiş baytları doğrudan borç almak üzere sağlanır; ek bellek ataması ve hizalama gereksinimi yoktur
- Tamamen güvenli Rust uygulaması; `unsafe` kullanım oranı sıfır

## Kullanım Demo'su

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Monotonik azalmayan ofset dizisi oluşturun; örn. SST blok konumları veya ters diziler.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Rastgele okuma ve ardıl sorgu.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Toplu rastgele okuma.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Serilenmiş baytlardan doğrudan sıfır kopyalama görünümü oluşturun.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Arayüz Açıklamaları

- `EliasFano`: Alt düzey depolamaya sahip kodlama-çözme yapısı; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` sağlar
- `EliasFanoRef`: Serilenmiş baytlara veya `EliasFano`'ya dayanan sıfır kopyalama salt-okunur görünüm; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` sağlar
- `Iter`: Tüm değerleri sırayla gezen yineleyici; `Iterator` ve `ExactSizeIterator` uygular
- `Error`: Kodlama veya doğrulama başarısız olduğunda dönen hata enum'i; `Display` ve `core::error::Error` uygular
