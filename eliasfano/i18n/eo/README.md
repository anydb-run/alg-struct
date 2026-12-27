# eliasfano

Kompakta Elias-Fano-kodiga kaj malkodiga biblioteko por monotonaj ne-malkreskaj `u64`-sekvencoj, subtenanta `no_std` kaj senkopie pruntitajn rigardilojn, kaj per [fearless_simd](https://crates.io/crates/fearless_simd) akcelanta amasan disigon kaj restarigon de altaj kaj malaltaj bitoj.

Taŭga por spaco-sentemaj scenaroj kun ordigitaj entjersekvencoj, kiel indeksoj de SST-blokaj deŝivoj kaj inversaj listoj.

${ ./bench.md }

## Trajtoj

- Kombinas bit-kompaktan malaltbitan aron kun unuara-koda altbita bitmapo; la uzata spaco proksimas al la teoria malsupra limo de informteorio
- Regule samplanta `select1`-indekso, kio ebligas hazardan aliron en konstanta tempo kaj rapidan serĉon de sekvantoj
- La serialiga formato enhavas magian nombron kaj version por kontrolado; dum malkodado strikte kontrolataj estas la longo, plenigaj bitoj, samplaj indeksoj, superfluaj limoj kaj monotoneco
- Provizas `EliasFanoRef` por rekte prunti la serialigitajn baitojn, sen bezono de plia memoriĝo aŭ alĝustigaj postuloj
- Plene sekura Rusta efektivigo, sen `unsafe`

## Ekzemplo de uzo

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Konstruu monotonan ne-malkreskan deŝovosekvencon, ekzemple poziciojn de SST-blokoj aŭ inversan liston.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Hazarda aliro kaj serĉo de sekvantoj.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Amasa hazarda aliro.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Konstruu senkopie pruntitan rigardilon rekte el la serialigitaj baitoj.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Interfaca priskribo

- `EliasFano`: Kodiga kaj malkodiga strukturo posedanta la suban memoron, kiu provizas `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` kaj `bits_per_entry`
- `EliasFanoRef`: Senkopie pruntita nur-lega rigardilo bazita sur serialigitaj baitoj aŭ `EliasFano`, kiu provizas `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` kaj `max_val`
- `Iter`: Iterilo por sinsekve trapasi ĉiujn valorojn, kiu efektivigas `Iterator` kaj `ExactSizeIterator`
- `Error`: Erara enumo redonata dum malsukceso de kodado aŭ kontrolado, kiu efektivigas `Display` kaj `core::error::Error`
