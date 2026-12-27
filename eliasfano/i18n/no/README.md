# eliasfano

Kompakt Elias-Fano-kode/avkode-bibliotek for monoton ikke-avtakende `u64`-sekvenser, med støtte for `no_std` og nullkopi-utlånsvyer, samt akselerert batchvis oppdeling og gjenoppretting av lav- og høyordener via [fearless_simd](https://crates.io/crates/fearless_simd).

Egnet for plasskritiske ordnede heltallssekvenser, som for eksempel SST-blokkforskyvningsindekser og inverserte lister.

${ ./bench.md }

## Funksjoner

- Kombinerer bitkompakt lavordentallagring med et unary-kodet høyordens bitkart, slik at plassbruken nærmer seg den informasjonsteoretiske nedre grensen.
- Regelmessig samplende `select1`-indekser som støtter tilfeldig tilgang med konstant tid og raske oppfølgersøk.
- Serialiseringsformatet inneholder et magisk tall og versjonskontroll; under avkoding valideres strengt lengde, utfyllingsbitar, samplingsindekser, overflow-grenser og monotoni.
- Tilbyr `EliasFanoRef` for direkte utlån av serialiserte bytes, uten behov for ekstra minnetildeling eller justeringskrav.
- Ren og sikker Rust-implementasjon, helt uten `unsafe`.

## Bruksempel

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Konstruer en monoton ikke-avtakende forskyvningssekvens, for eksempel SST-blokkeposisjoner eller en inversert liste.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Tilfeldig tilgang og oppfølgersøk.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batchvis tilfeldig tilgang.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Konstruer en nullkopi-utsikt direkte fra serialiserte bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Grensesnittoversikt

- `EliasFano`: En kode-/avkodingsstruktur som eier den underliggende lagringen og tilbyr `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` og `bits_per_entry`.
- `EliasFanoRef`: En nullkopi-utsikt bare for lesing, basert på serialiserte bytes eller en `EliasFano`, og tilbyr `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` og `max_val`.
- `Iter`: En iterator som går gjennom alle verdiene i rekkefølge og implementerer `Iterator` og `ExactSizeIterator`.
- `Error`: En feilenummerering som returneres ved feil under koding eller validering, og som implementerer `Display` og `core::error::Error`.
