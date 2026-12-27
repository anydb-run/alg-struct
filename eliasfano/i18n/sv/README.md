# eliasfano

En kompakt Elias-Fano-bibliotek för kodning och avkodning av monotont icke-avtagande `u64`-sekvenser, med stöd för `no_std` och nollkopierade lånevyer, samt accelererad batchvis uppdelning och återställning av höga och låga bitar via [fearless_simd](https://crates.io/crates/fearless_simd).

Lämplig för utrymmeskänsliga scenarier med ordnade heltalssekvenser, såsom SST-blockförskjutningsindex och inversa listor.

${ ./bench.md }

## Funktioner

- Kombinationen av en bitkomprimerad lågbitarsarray och en unary-kodad högbitarsbitbild ger en lagringslösning vars utrymme ligger nära informationsteoretiska gränser.
- Regelbunden samplingsbaserad `select1`-indexering möjliggör slumpmässig läsning i konstant tid och snabba efterföljarförfrågningar.
- Serialiseringsformatet innehåller en magisk siffra och versionskontroll; under avkodning verifieras längd, fyllnadsbitar, samplingsindex, overflow-gränser och monotonicitet strikt.
- Tillhandahåller `EliasFanoRef` för direkt lån av serialiserade bytes, utan extra minnesallokering eller justeringskrav.
- Ren och säker Rust-implementation, helt utan `unsafe`.

## Användningsexempel

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Skapa en monotont icke-avtagande förskjutningssekvens, till exempel SST-blockpositioner eller en invers lista.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Slumpmässig läsning och efterföljarförfrågningar.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batchvis slumpmässig läsning.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Skapa en nollkopierad vy direkt från serialiserade bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Gränssnittsbeskrivning

- `EliasFano`: En kodnings- och avkodningsstruktur som äger den underliggande lagringen och tillhandahåller `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` och `bits_per_entry`
- `EliasFanoRef`: En nollkopierad skrivskyddad vy baserad på serialiserade bytes eller en `EliasFano`, som tillhandahåller `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` och `max_val`
- `Iter`: En iterator som itererar över alla värden i ordning och implementerar `Iterator` samt `ExactSizeIterator`
- `Error`: En feluppräkning som returneras vid kodnings- eller valideringsfel, implementerar `Display` samt `core::error::Error`
