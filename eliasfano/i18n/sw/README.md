# eliasfano

Maktaba nyembamba ya uandikishaji na uondoaji wa Elias-Fano inayolenga mifuatano ya `u64` isiyopungua, inayounga mkono `no_std` na maoni ya kukopa bila kuiga data, na inayotumia [fearless_simd](https://crates.io/crates/fearless_simd) kuharakisha ugawaji na urejeshaji wa vikundi vya biti za chini na za juu.

Inafaa kwa hali za mifuatano ya nambari kamili zilizopangwa zinazotumia nafasi ndogo, kama vile fahirisi za ofseti za sehemu za SST na orodha zilizogeuzwa.

${ ./bench.md }

## Sifa

- Huhifadhi pamoja array ya biti za chini yenye msongamano na ramani ya biti ya biti za juu iliyotumia uandikishaji wa unari, hivyo nafasi inayotumiwa inakaribia kikomo cha chini cha kinadharia cha taarifa
- Hutumia fahirisi za `select1` zilizosampuliwa kwa vipindi, ikiruhusu usomaji nasibu wa muda thabiti na utafutaji wa haraka wa kizazi kinachofuata
- Muundo wa uandikishaji una namba ya utambulisho na uthibitishaji wa toleo; wakati wa uondoaji, uthibitishaji mkali wa urefu, biti za kujaza, fahirisi za sampuli, mipaka ya kupindukia na utaratibu usiopungua hufanyika
- Hutoa `EliasFanoRef` ili kukopa moja kwa moja baiti zilizowekwa, bila mahitaji ya ugawaji wa kumbukumbu ziada au ulinganishaji
- Utekelezaji safi wa Rust salama, bila `unsafe` hata kidogo

## Mfano wa matumizi

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Jenga mfuatano wa ofseti usiopungua, kama vile mahali pa sehemu za SST au orodha zilizogeuzwa.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Fanya usomaji nasibu na utafutaji wa kizazi kinachofuata.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Fanya usomaji nasibu wa vikundi.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Jenga maoni ya kukopa bila kuiga data moja kwa moja kutoka kwa baiti zilizowekwa.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Maelezo ya kiolesura

- `EliasFano`: Muundo wa uandikishaji na uondoaji wenye uhifadhi wa msingi, unaotoa `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` na `bits_per_entry`
- `EliasFanoRef`: Maoni ya kusoma tu yasiyohitaji kuiga data, yaliyotokana na baiti zilizowekwa au `EliasFano`, yanayotoa `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` na `max_val`
- `Iter`: Itereta inayopitia thamani zote kwa mpangilio, ikiwa na utekelezaji wa `Iterator` na `ExactSizeIterator`
- `Error`: Orodha ya makosa yanayorudishwa wakati uandikishaji au uthibitishaji hushindwa, ikiwa na utekelezaji wa `Display` na `core::error::Error`
