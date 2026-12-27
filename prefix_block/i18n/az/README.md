# prefix_block

Deterministik, yenidən başladılma nöqtələri əsaslı prefiks artımlı sıralı blok kodlaşdırma və dekodlaşdırma kitabxanası; `no_std` və sıfır köçürməli icarə görünüşlərini dəstəkləyir.

[eliasfano](https://crates.io/crates/eliasfano) vasitəsilə yenidən başladılma nöqtələrinin bayt ofsetlərini kompakt şəkildə indeksləyir, [fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə qonşu açarların ortaq prefiks uzunluğunu vektorlaşdırılmış hesablama ilə müəyyənləşdirir; SST məlumat blokları və kompakt obyekt metaməlumat blokları üçün uyğundur.

${ ./bench.md }

## Xüsusiyyətlər

- Yazılan açarların bayt sırasına görə artan qaydada olması ciddi tələb olunur; təkrarlanan və ya qeyri-sıralı açarlar rədd edilir
- Tam açarlar və prefiks artımlı son hissələr yenidən başladılma intervalına görə saxlanılır; dəyişən uzunluqlu tam ədəd kodlaşdırması ilə təkrarlanan prefikslərin yükü azaldılır
- Yenidən başladılma nöqtələrinin bayt ofsetləri Elias-Fano kodlaşdırması ilə saxlanılır; dekodlaşdırma tərəfi sıfır köçürməli görünüş vasitəsilə ikili axtarışla mövqeyi müəyyənləşdirir
- Son hissədə maqik nömrə, versiya, ehtiyat bayraqları və uzunluq yoxlaması var; kəsilmiş, zədələnmiş və ya qeyri-qanuni düzənliyə malik girişlər üçün xəta qaytarılır, çöküntü yaranmır
- `get` yığımdan xaric ayırmadan axtarış aparır və icarəyə alınmış qiymət dilimini qaytarır; ardıcıl və tərs istiqamətli keçidi dəstəkləyən ikiistiqamətli kursor təmin edilir
- Tamamilə təhlükəsiz Rust tətbiqi, heç bir `unsafe` yoxdur

## İstifadə nümunəsi

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Bayt sırasına görə ciddi şəkildə artan çoxmüstəqil obyekt açarlarını yazın.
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

  // Sıfır köçürmə ilə yoxlayın və nöqtə üzrə axtarış həyata keçirin.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Hədəfdən kiçik olmayan ilk açarı tapın və ardınca keçin.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Arayüz izahı

- `DEFAULT_RESTART_INTERVAL`: Yenidən başladılma nöqtələri arasındakı standart aralıq sabiti
- `BlockBuilder`: Blok qurucusu; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` metodlarını təmin edir
- `BlockRef`: Seriyalaşdırılmış baytlara əsaslanan sıfır köçürməli yalnız-oxu görünüşü; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` metodlarını təmin edir
- `Cursor`: İkiistiqamətli kursor; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` metodlarını təmin edir
- `common_prefix_len`: Vektor əmrlərindən istifadə edərək iki bayt diliminin ən uzun ortaq prefiks uzunluğunu hesablayır
- `Error`: Qurulma və yoxlama uğursuz olduqda qaytarılan xəta enumu; `Display` və `core::error::Error` interfeyslərini həyata keçirir
