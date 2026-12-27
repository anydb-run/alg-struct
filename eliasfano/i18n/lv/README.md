# eliasfano

Kompakta Elias–Fano kodēšanas/atkodēšanas biblioteka monotoni nemazinošām `u64` secībām, kas atbalsta `no_std` un nullekopas aizguļšanas skatus, kā arī paātrina kopīgu augsto/zemo bitu sadalīšanu un atjaunošanu ar [fearless_simd](https://crates.io/crates/fearless_simd).

Piemērots telpas jutīgām kārtotām veselo skaitļu secībām, piemēram, SST bloku nobīdes indeksiem un apgrieztajiem sarakstiem.

${ ./bench.md }

## Iezīmes

- Bitu kompakts zemo bitu masīvs un vienkāršā kodēta augsto bitu karte kopīgai uzglabāšanai; telpas izmantošana tuvu informācijas teorijas apakšējai robežai
- Regulāri paraugus `select1` indeksi nodrošina nejaušu lasīšanu konstantā laikā un ātras nākamā elementa izpētes
- Serializācijas formātā ir maģiskais skaitlis un versijas pārbaude; atkodēšanas fāzē stingri tiek validēts garums, pildījuma biti, paraugu indeksi, pārtēra robežas un monotonitāte
- Piedāvā `EliasFanoRef`, kas tieši aizguļ serializētos baitus bez papildu atmiņas piesaistes un izlīdzināšanas prasukumiem
- Pilnīgi droša Rust implementācija, bez `unsafe`

## Lietošanas paraugs

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Izveido monotonu nemazinošu nobīdes secību, piem., SST bloku pozīcijas vai apgriezto sarakstu.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Nejauša lasīšana un nākamā elementa izpēte.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Kopīga nejauša lasīšana.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Nullekopas skata izveide tieši no serializētajiem baitiem.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Interfeisa apraksts

- `EliasFano`: kodēšanas/atkodēšanas struktūra ar pamatglabāšanu; piedāvā `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: nullekopas, tikai-lasāms skats uz serializētajiem baitiem vai `EliasFano`; piedāvā `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: secīgs visu vērtību iterators; implementē `Iterator` un `ExactSizeIterator`
- `Error`: kļūdu saraksts, ko atgriež, ja kodēšana vai validācija neizdodas; implementē `Display` un `core::error::Error`
