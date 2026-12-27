# eliasfano

Kompaktiška Elias-Fano kodavimo ir dekodavimo biblioteka, skirta monotoniškai nenukylančioms `u64` sekoms, palaikanti `no_std` ir nulinio kopijavimo pasiskolintus vaizdus, [fearless_simd](https://crates.io/crates/fearless_simd) pagalba spartinanti masinį aukštųjų ir žemųjų bitų skaidymą bei atkūrimą.

Tinka erdvei jautrioms tvarkytoms sveikųjų skaičių sekoms, pvz., SST blokų poslinkių indeksams ir atvirkštinėms sąrašoms.

${ ./bench.md }

## Savybės

- Bitiškai kompaktus mažųjų bitų masyvas ir vienarūšiškai koduotas aukštųjų bitų bitų žemėlapis, saugomi kartu; naudojama erdvė artima informacinės teorijos apatinei ribai.
- Reguliariai imami `select1` indekso mėginiai, užtikrinantys pastovaus laiko atsitiktinę prieigą ir sparčius sekimo užklausimus.
- Sekimo formatas turi maginį skaičių ir versijos patikrą; dekodavimo etape griežtai tikrinami ilgis, papildymo bitai, imčių indeksai, perpildymo ribos ir monotoniškumas.
- Suteikia `EliasFanoRef`, leidžiantį tiesiogiai pasiskolinti sekimo baitus be papildomo atminties skyrimo ir be išlyginimo reikalavimų.
- Visiškai saugus Rust įgyvendinimas, be jokio `unsafe`.

## Naudojimo pavyzdys

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Sukurkite monotoniškai nenukylančią poslinkių seką, pvz., SST blokų pozicijas ar atvirkštinį sąrašą.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Atsitiktinė prieiga ir sekimo užklausos.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Masinė atsitiktinė prieiga.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Nulinio kopijavimo vaizdo kūrimas tiesiogiai iš sekimo baitų.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Sąsajų aprašymas

- `EliasFano`: kodavimo ir dekodavimo struktūra su pagrindiniu saugojimu; suteikia `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`.
- `EliasFanoRef`: nulinio kopijavimo tik skaitymo vaizdas, pagrįstas sekimo baitais arba `EliasFano`; suteikia `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`.
- `Iter`: eilės tvarka peržengiantis visas reikšmes iteratorius; įgyvendina `Iterator` ir `ExactSizeIterator`.
- `Error`: klaidų perėmąjas, grąžinamas kodavimo ar patikros nesėkmės atveju; įgyvendina `Display` ir `core::error::Error`.
