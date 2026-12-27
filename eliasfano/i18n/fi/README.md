# eliasfano

Kompakti Elias-Fano -koodaus- ja -purkukirjasto monotonisesti epäeneville `u64`-jonoille, joka tukee `no_std`-ympäristöä ja nollakopiointiin perustuvia lainanäkymiä sekä hyödyntää [fearless_simd](https://crates.io/crates/fearless_simd) -kirjastoa alimpien ja ylimpien bittien erottelun ja palautuksen nopeuttamiseen.

Soveltuu tilaan herkkien järjestettyjen kokonaislukujonojen sovelluksiin, kuten SST-lohkoffsettindeksointi ja invertoidut listat.

${ ./bench.md }

## Ominaisuudet

- Tiivis alhasten bittien bittijono yhdistettynä unaarikoodattuun ylästen bittien bittikarttaan, mikä saavuttaa lähes informaatio-teoreettisen alarajan
- Säännöllinen `select1`-indeksin otanta tukee vakioaikaisaa satunnaishakua ja nopeaa seuraajakyselyä
- Serialisointiformaatti sisältää magiavalon ja versiotarkistuksen; dekoodauksessa tarkistetaan tiukasti pituus, täytösbittit, otantaindeksit, ylivuotorajat ja monotonisuus
- Tarjoaa `EliasFanoRef`in, joka lainaa suoraan serialisoitujen bajettien, ei vaadi lisämisteön allokaatiota tai järjestystä
- Kokonaisvaltaisesti turvallinen Rust-toteutus, ilman `unsafe`-koodeja

## Käyttöesimerkki

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Rakenna monotonisesti ei-vähenevä offsettijono, kuten SST-lokkokohdat tai invertoidut listat.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Satunnaishaku ja seuraajakysely.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Eräsatoiminen satunnaishaku.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Rakenna nollakopioiden näkymä suoraan serialisoitujen bajettien pohjalta.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Rajapintakuvaus

- `EliasFano`: koodaus- ja dekoodausrakenne, joka hallitsee pohjamisteön, ja tarjoaa `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: nollakopioiden vain-lukuun näkymä, joka perustuu serialisoituihin bajetteihin tai `EliasFano`-olioon, ja tarjoaa `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: iterattori, joka käy kaikki arvot läpi järjestyksessä, ja toteuttaa `Iterator`in ja `ExactSizeIterator`in
- `Error`: virheenumeraatio, jota palautetaan, kun koodaus tai tarkistus epäonnistuu, ja toteuttaa `Display`n ja `core::error::Error`n
