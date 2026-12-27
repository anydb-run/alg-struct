# eliasfano

Kompaktna biblioteka za Elias-Fano kodiranje i dekodiranje monotonih neopadajućih nizova `u64`, s podrškom za `no_std` i posuđene prikaze bez kopiranja te ubrzanim grupnim razdvajanjem i ponovnim spajanjem nižih i viših bitova putem [fearless_simd](https://crates.io/crates/fearless_simd).

Primjenjivo na scenario uređenih nizova cijelih brojeva osjetljivih na prostor, poput indeksa pomaka SST blokova i invertnih lista.

${ ./bench.md }

## Značajke

- Kombinirano pohranjivanje bitno kompaktnog niza nižih bitova i bitovne slike viših bitova s unary kodiranjem; zauzeta prostora približava se donjoj granici informacijske teorije
- Periodično uzorkovani indeks `select1` omogućuje nasumično čitanje u konstantnom vremenu i brzo upit sljedećeg elementa
- Format serializacije sadrži čarobni broj i provjeru verzije; tijekom dekodiranja strogo se provjeravaju duljina, upotpunjenjem, uzorkovani indeksi, granice prelijevanja i monotonost
- Pruža `EliasFanoRef` za izravno posuđivanje serializiranih bajtova, bez dodatne alokacije memorije i zahtjeva za poravnanjem
- Čista sigurna implementacija u Rustu, bez `unsafe` koda

## Primjer uporabe

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Izgradite monoton neopadajući niz pomaka, npr. položaje SST blokova ili invertni popis.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Nasumično čitanje i upit sljedećeg elementa.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Grupno nasumično čitanje.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Izravno izgradite prikaz bez kopiranja iz serializiranih bajtova.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Opis sučelja

- `EliasFano`: struktura za kodiranje i dekodiranje koja upravlja temeljnim pohranjivanjem, pruža `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` i `bits_per_entry`
- `EliasFanoRef`: samočitljivi prikaz bez kopiranja zasnovan na serializiranim bajtovima ili strukturi `EliasFano`, pruža `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` i `max_val`
- `Iter`: iteratore koji redom prolazi kroz sve vrijednosti, implementira `Iterator` i `ExactSizeIterator`
- `Error`: enumeracija pogrešaka koja se vraća pri neuspjehu kodiranja ili provjere, implementira `Display` i `core::error::Error`
