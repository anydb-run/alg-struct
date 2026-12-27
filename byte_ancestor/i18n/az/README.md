# Bayt prefiks indeksi

`PrefixIndex` oxumaya üstünlük verilən yönləndirmə və abunəlik cədvəlləri üçün dəyişməz snapşotlar qurur. Qonşu budaqları ardıcıl düyün intervalında saxlayır, ümumi yol yalnız bir nüsxə ilə qorunur. Sorğu tək bir yol boyunca uyğunlaşdırılır, xatirə ayrılmır, simvol kodlamasından asılı deyil.

## İstifadə

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` qısadana uzuna doğru prefiks bayt saylarını və qiymət istinadlarını qaytarır. Yönləndirmə əvvəl qeyri-fəaliyyətə keçmiş qeydləri süzgəcdən keçirir, sonra son elementi götürür. Abunəlik bütün uyğunluqları saxlayır. Boş prefiks istənilən açara uyğun gəlir, təkrarlanan prefiksdə son qiymət götürülür, eyni prefiksdə bir neçə abunəçi əvvəlcə qruplaşdırılmalıdır.

Qurulma zamanı baytlara görə stabil sıralama aparılır, sonra ümumi prefiksə görə qruplaşdırılır. Sorğu tək budaqlı və ya bütün baş baytları əhatə edən düyünə çatdıqda birbaşa mövqe təyin olunur, digər düyünlərdə isə ikilik axtarış tətbiq olunur, sonra tam etiket müqayisə edilir. Budaq sayı tək baytın qiymət diapazonu ilə məhdudlaşdırılır, müddət sorğu açarının uzunluğu ilə xətti artır. Yeniləmə snapşotun yenidən qurulmasını tələb edir, keçid dövründə köhnə və yeni indekslər və qurulma buferi üçün xatirə eyni anda ayrılmalıdır.
