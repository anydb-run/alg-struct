# prefix_block

Belirleyici yeniden başlatma noktası önek-artış sıralı blok kodlama/kod çözme kütüphanesi; `no_std` ve sıfır kopyalamalı ödünç alınmış görünümleri destekler.

[eliasfano](https://crates.io/crates/eliasfano) ile yeniden başlatma noktalarının bayt ofsetlerini sıkıştırılmış biçimde indeksler, [fearless_simd](https://crates.io/crates/fearless_simd) ile komşu anahtarların ortak önek uzunluklarını vektörel olarak hesaplar; SST veri blokları ve sıkıştırılmış nesne meta veri blokları için uygundur.

${ ./bench.md }

## Özellikler

- Yazılan anahtarların bayt sırasına göre artan olması zorunludur; yinelenen veya sırasız anahtarlar reddedilir.
- Yeniden başlatma aralıklarında tam anahtarları ve önek-artış eklerini saklar; değişken uzunluklu tamsayı kodlamasıyla tekrarlayan önek yükünü azaltır.
- Elias-Fano kodlamasıyla yeniden başlatma noktalarının bayt ofsetlerini kodlar; kod çözme tarafı sıfır kopyalamalı görünümler üzerinden ikili arama ile konumlandırma yapar.
- Sonunda sihirli sayı, sürüm, ayrılmış bayraklar ve uzunluk doğrulaması bulunur; kesilmiş, bozulmuş veya geçersiz düzenli girdilerde çökme tetiklemeden hata döndürür.
- `get` yığın tahsisatı yapmadan arama gerçekleştirir ve ödünç alınmış bir değer dilimi döndürür; ileri ve geri yönde gezinmeyi destekleyen çift yönlü bir imleç sağlar.
- Saf güvenli Rust uygulamasıdır; `unsafe` kullanılmaz.

## Kullanım Örneği

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Bayt sırasına göre kesin olarak artan çok kiracılı nesne anahtarlarını yazar.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Sıfır kopyalamalı doğrulama yapar ve nokta sorgusu gerçekleştirir.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Hedeften büyük veya eşit olan ilk anahtara konumlanır ve ileriye doğru gezinir.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Arayüz Açıklamaları

- `DEFAULT_RESTART_INTERVAL`: Varsayılan yeniden başlatma noktası aralığı sabiti.
- `BlockBuilder`: Blok oluşturucu; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` sağlar.
- `BlockRef`: Serileştirilmiş baytlara dayalı sıfır kopyalamalı salt okunur görünüm; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` sağlar.
- `Cursor`: Çift yönlü imleç; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` sağlar.
- `common_prefix_len`: Vektörel komutlar aracılığıyla iki bayt diliminin en uzun ortak önek uzunluğunu hesaplar.
- `Error`: Oluşturma ve doğrulama hatalarında döndürülen hata numaralandırması; `Display` ve `core::error::Error` uygular.
