# eliasfano

Kompakt Elias-Fano-bibliotek for koding og dekoding av monotont ikkje-avtakande rekkjer av `u64`, med støtte for `no_std` og nullkopierte lånte visingar, og med batchvis deling og gjenoppretting av låge og høge bitar akselerert via [fearless_simd](https://crates.io/crates/fearless_simd).

Passar for plasskrevjande scenario med ordna heiltalsrekkjer, som SST-blokkforskyvningsindeksar og inverslisteindeksar.

${ ./bench.md }

## Funksjonar

- Kombinert lagring av eit bitkompakt lågbitararray og eit unary-koda høgbitarbitkart, med plassbruk nær den informasjonsteoretiske nedre grensa
- Regelmessig sampla `select1`-indeks som støttar tilfeldig tilgang i konstant tid og raske oppfølgjarspørsmål
- Serialiseringsformatet har ein magisk byte og versjonskontroll; under dekoding blir lengd, fyllbitar, samplingsindeksar, overflytsgrenser og monotoni strengt validerte
- Tilbyr `EliasFanoRef` for direkte låning av serialiserte bytear, utan ekstra minnetildeling eller justeringskrav
- Reint trygt Rust-implementation, utan noko `unsafe`

## Brukardøme

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Konstruer ein monotont ikkje-avtakande forskyvningsrekke, til dømes SST-blokkeposisjonar eller ein inversliste.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Tilfeldig tilgang og oppfølgjarspørsmål.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batchvis tilfeldig tilgang.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Konstruer ein nullkopierte vising direkte frå serialiserte bytear.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Grensesnittskildring

- `EliasFano`: Ein koding-/dekodingsstruktur med den underliggjande lagringa, som tilbyr `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` og `bits_per_entry`
- `EliasFanoRef`: Ein nullkopierte, berre-lesande vising basert på serialiserte bytear eller ein `EliasFano`, som tilbyr `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` og `max_val`
- `Iter`: Ein iterator som går gjennom alle verdiane i rekkjefølgje og implementerer `Iterator` og `ExactSizeIterator`
- `Error`: Ei feilenummerering som blir returnert ved feil under koding eller validering, og som implementerer `Display` og `core::error::Error`
