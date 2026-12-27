# eliasfano

Kompakt Elias-Fano-kodnings- og -afkodningsbibliotek til monotont ikke-faldende `u64`-sekvenser. Understøtter `no_std` og nul-kopi-lånede visninger samt accelererer batchvis opdeling og gendannelse af lav- og højordener via [fearless_simd](https://crates.io/crates/fearless_simd).

Velegnet til pladsfølsomme sekvenser af ordnede heltal, f.eks. SST-blokforskydningsindekser og inverserede lister.

${ ./bench.md }

## Funktioner

- Kombineret lagring af pladskompakt lavordentabel og unært kodet højordensbitmap; pladsforbruget ligger tæt på den informationsteoretiske nedre grænse
- Regelmæssigt samplerede `select1`-indekser understøtter tilfældig adgang i konstant tid og hurtige efterfølgerspørgsmål
- Serialiseringsformatet indeholder magisk tal og versionskontrol; afkodningsfasen validerer strengt længde, fyldbits, samplingsindekser, overflowgrænser og monotonicitet
- Tilbyder `EliasFanoRef`, som direkte låner de serialiserede bytes uden yderligere hukommelsestildeling eller justeringskrav
- Ren sikker Rust-implementering uden `unsafe`

## Brugs eksempler

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Konstruer en monotont ikke-faldende forskydningssekvens, f.eks. SST-blokpositioner eller en inverseret liste.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Tilfældig adgang og efterfølgerspørgsmål.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batchvis tilfældig adgang.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Konstruer en nul-kopi-visning direkte fra de serialiserede bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Grænsefladebeskrivelse

- `EliasFano`: Kodnings- og afkodningsstruktur med den underliggende lagring. Tilbyder `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Nul-kopi-læsevisning baseret på serialiserede bytes eller en `EliasFano`. Tilbyder `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Iterator, der gennemløber alle værdier i rækkefølge. Implementerer `Iterator` og `ExactSizeIterator`
- `Error`: Fejlenummeration, der returneres ved kodnings- eller valideringsfejl. Implementerer `Display` og `core::error::Error`
