# eliasfano

'n Kompakte Elias-Fano-koderings- en -dekodeerbibliotheek vir monotoon nie-afnemende `u64`-reekse, met `no_std`-ondersteuning en nul-kopie-leenbeskouings, versnel deur [fearless_simd](https://crates.io/crates/fearless_simd) vir massale hoë- en laebitsplitsing en -herstel.

Geskik vir ruimtegevoelige geordende heelgetalreeks-toepassings soos SST-blokverskuiwingsindekse en omgekeerde lysse.

${ ./bench.md }

## Kenmerke

- Kombineer 'n bitkompakte laebitsarray met 'n unêre-gekodeerde hoëbits-bitkaart vir berging; ruimtegebruik naby die inligtingsteoretiese ondergrens
- Gereeld bemonsterde `select1`-indekse, wat ewekansige toegang in konstante tyd en vinnige opvolgnavrae ondersteun
- Die serialiseringsformaat bevat 'n magiese getal en weergawebevestiging; tydens dekodeering word lengte, vulbitte, bemonsteringsindekse, oorstroomgrense en monotoniteit streng gevalideer
- Verskaf `EliasFanoRef` om geserialiseerde grepe direk te leen, sonder bykomende geheueallokasie of uitlyningvereistes
- 'n Volledig veilige Rust-implementering, sonder enige `unsafe`

## Gebruiksdemonstrasie

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Bou 'n monotoon nie-afnemende verskuiwingsreeks, soos SST-blokposisies of 'n omgekeerde lys.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Ewekansige toegang en opvolgnavrae.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Massale ewekansige toegang.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Bou 'n nul-kopie-beskouing direk uit geserialiseerde grepe.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Oorsig van die koppelvlak

- `EliasFano`: 'n Koderings- en dekodeerstruktuur met onderliggende berging; verskaf `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: 'n Nul-kopie-slegs-leesbeskouing gebaseer op geserialiseerde grepe of `EliasFano`; verskaf `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: 'n Iterater wat alle waardes in volgorde deurgaan; implementeer `Iterator` en `ExactSizeIterator`
- `Error`: 'n Fout-enum wat teruggegee word wanneer kodering of validasie misluk; implementeer `Display` en `core::error::Error`
