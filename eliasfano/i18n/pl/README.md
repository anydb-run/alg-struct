# eliasfano

Kompaktowa biblioteka kodowania i dekodowania Elias-Fano dla monotonicznie niemalejących sekwencji `u64`, obsługująca tryb `no_std` oraz widoki pożyczkowe bez kopiowania, z przyspieszeniem masowego rozdziału i odtwarzania bitów niższych i wyższych dzięki [fearless_simd](https://crates.io/crates/fearless_simd).

Zastosowanie w scenariuszach wrażliwych na rozmiar pamięci, takich jak indeksy przesunięć bloków SST czy listy odwrócone, oparte na uporządkowanych sekwencjach liczb całkowitych.

${ ./bench.md }

## Funkcjonalności

- Złożone przechowywanie: kompaktowa bitowa tablica bitów niższych oraz bitmapa bitów wyższych kodowana unarnie, z zużyciem pamięci bliskim dolnej granicy teorii informacji
- Okresowe próbkowanie indeksu `select1`, umożliwiające losowy dostęp w stałym czasie oraz szybkie zapytania o następny element
- Format serializacji zawiera sygnaturę magiczną i weryfikację wersji; na etapie dekodowania ściśle weryfikowane są długość, bity wypełniające, indeksy próbek, granice przepełnienia i monotoniczność
- Struktura `EliasFanoRef` pozwala bezpośrednio pożyczać zserializowane bajty, bez dodatkowego alokowania pamięci i bez wymogów wyrównania
- W pełni bezpieczna implementacja w Rust, zero `unsafe`

## Przykład użycia

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Skonstruuj monotonicznie niemalejącą sekwencję przesunięć, np. pozycje bloków SST lub listy odwrócone.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Losowy dostęp i zapytanie o następny element.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Masowy losowy dostęp.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Skonstruuj widok bez kopiowania bezpośrednio z zserializowanych bajtów.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Opis interfejsu

- `EliasFano`: struktura kodująco/dekodująca z własnym pamiętaniem podłoża; udostępnia `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: widok tylko do odczytu bez kopiowania, oparty na zserializowanych bajtach lub strukturze `EliasFano`; udostępnia `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: iterator przechodzący po wszystkich wartościach w kolejności; implementuje `Iterator` i `ExactSizeIterator`
- `Error`: wyliczenie błędów zwracanych przy niepowodzeniu kodowania lub weryfikacji; implementuje `Display` i `core::error::Error`
