# ptr_mph

Statik yeganə açarlar çoxluğuna yönəlmiş PtrHash minimal mükəmməl hash kitabxanası, `no_std` və sıfır köçürməli icarə görünüşünü dəstəkləyir; daşma yenidən xəritələndirməsini sıxmaq üçün [eliasfano](https://crates.io/crates/eliasfano) istifadə edir, bayt açarlarının hashını [ihash](https://crates.io/crates/ihash) vasitəsilə təmin edir və toplu hash qarışdırması ilə başlanğıc qiymətlərinin hesablanmasını sürətləndirmək üçün [fearless_simd](https://crates.io/crates/fearless_simd) dəstəyindən yararlanır.

Sözlük indeksləri, statik marşrut cədvəlləri, yalnız oxunan açar-dəyər anbarları kimi aşağı yaddaş tutumu və sabit vaxtla yer müəyyənləşdirməyə yönəlmiş ssenarilərdə istifadə olunur.

${ ./bench.md }

## Xüsusiyyətlər

- Sabit genişlikli başlanğıc qiymətlərindən və 60/30 əyri qablaşdırma strategiyasından istifadə edir; böyük qablar əvvəlcə yerləşdirilir və məhdud kukanova qovulması mexanizmi ilə tamamlanır.
- Daşma yuvaları [eliasfano](https://crates.io/crates/eliasfano) vasitəsilə monoton azalmayan ardıcıllıq kimi kodlaşdırılır və sıfır köçürməli icarə sorğularını dəstəkləyir.
- Quraşdırma mərhələsində təkrarlanan hashları aşkarlayır və daxilolmanı rədd edir ki, səssiz toqquşmaların qarşısı alınsın.
- Serializasiya formatı maqik ədəd və versiya yoxlamasını ehtiva edir; dekodlama mərhələsində başlıq sahələri, uzunluq sərhədləri və yenidən xəritələndirmə qiymətlərinin diapazonu ciddi şəkildə yoxlanılır.
- `PtrMphRef` serializasiya edilmiş baytları birbaşa icarəyə götürməyə imkan verir; əlavə yaddaş ayrılması və hizalama tələbləri yoxdur.
- Tam təhlükəsiz Rust implementasiyası, `unsafe` istifadə olunmayıb.

## İstifadə nümunəsi

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Statik string açarlar çoxluğuna əsasən minimal mükəmməl hash cədvəli qurun.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Hər bir açarın 0..len aralığındakı yuvaya yeganə şəkildə xəritələndirildiyini yoxlayın.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD-dən istifadə edərək sorğu indekslərini toplu şəkildə qarışdırın.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Serializasiya edilmiş baytlardan birbaşa sıfır köçürməli görünüş yaradın.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Arayüz izahı

- `PtrMph`: Alt səviyyəli yaddaş saxlayan minimal mükəmməl hash cədvəli; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` metodlarını təqdim edir.
- `PtrMphRef`: Serializasiya edilmiş baytlara və ya `PtrMph` obyektinə əsaslanan sıfır köçürməli yalnız oxunan görünüş; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` metodlarını təqdim edir.
- `Error`: Quraşdırma və dekodlama zamanı baş verən uğursuzluqlar üçün qaytarılan xəta enumu; `Display` və `core::error::Error` interfeyslərini həyata keçirir.
