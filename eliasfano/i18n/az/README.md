# eliasfano

Monoton azalmayan `u64` ardıcıllıqları üçün yığcam Elias-Fano kodlaşdırma və kodun açılması kitabxanası; `no_std` və sıfır köçürməli borclanma görünüşlərini dəstəkləyir, həmçinin [fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə toplu yüksək və aşağı bitlərin bölünməsini və bərpasını sürətləndirir.

SST bloklarının ofset indeksi, tərs indeks siyahıları kimi yerdən həssas sıralanmış tam ədəd ardıcıllığı senariləri üçün uyğundur.

${ ./bench.md }

## Xüsusiyyətlər

- Bit baxımından yığcam aşağı bit massivləri və unar kodlaşdırılmış yüksək bit bit xəritələrinin birləşdirilmiş saxlanması; yerdən baxımdan informasiya nəzəriyyəsinin aşağı həddinə yaxındır.
- Müntəzəm seçməli `select1` indeksi; sabit vaxtla təsadüfi oxuma və sürətli sonrakı element sorğusunu dəstəkləyir.
- Seriyalaşdırma formatı maqik ədəd və versiya yoxlaması ilə təchiz olunub; dekodlama mərhələsində uzunluq, doldurma bitləri, seçmə indeksi, daşma sərhədləri və monotonluq ciddi şəkildə yoxlanılır.
- Əlavə yerdəyişmə və hizalama tələbləri olmadan seriyalaşdırılmış baytları birbaşa borclanmağa imkan verən `EliasFanoRef` təqdim olunur.
- Tam təhlükəsiz Rust tətbiqi, sıfır `unsafe` bloku.

## İstifadə nümunəsi

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST bloklarının mövqeləri və ya tərs indeks siyahıları kimi monoton artmayan ofset ardıcıllığı qurun.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Təsadüfi oxuma və sonrakı element sorğusu.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Toplu təsadüfi oxuma.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Seriyalaşdırılmış baytlardan birbaşa sıfır köçürməli görünüş yaradın.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Arayüz izahı

- `EliasFano`: Alttəməl saxlama sahəsinə sahib kodlaşdırma və kodun açılması strukturu; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` metodlarını təqdim edir.
- `EliasFanoRef`: Seriyalaşdırılmış baytlar və ya `EliasFano` əsasında yaradılan sıfır köçürməli yalnız-oxu görünüşü; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` metodlarını təqdim edir.
- `Iter`: Bütün qiymətləri ardıcıllıqla gəzən iterator; `Iterator` və `ExactSizeIterator` interfeyslərini həyata keçirir.
- `Error`: Kodlaşdırma və yoxlama uğursuz olduqda qaytarılan xəta enumu; `Display` və `core::error::Error` interfeyslərini həyata keçirir.
