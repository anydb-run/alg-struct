# eliasfano

Kompaktní knihovna pro kódování a dekódování ve formátu Elias–Fano pro monotónně nerostoucí posloupnosti `u64`, podporující `no_std` a nulkopírovací půjčená zobrazení, s akcelerací hromadného rozdělování a obnovování nižších a vyšších bitů prostřednictvím [fearless_simd](https://crates.io/crates/fearless_simd).

Vhodné pro prostorově citlivé scénáře s uspořádanými celočíselnými posloupnostmi, například indexy posunů bloků SST nebo inverzní seznamy.

${ ./bench.md }

## Funkce

- Kombinované uložení bitově kompaktního pole nižších bitů a bitové mapy vyšších bitů s unárním kódováním, dosahující prostoru blízkého informačně-teoretické dolní mezi
- Pravidelně vzorkovaný index `select1` umožňuje náhodný přístup za konstantní čas i rychlé dotazy na následovníka
- Sériový formát obsahuje magické číslo a ověření verze; při dekódování se přísně ověřuje délka, výplňové bity, vzorkovací indexy, hranice přetečení i monotónnost
- `EliasFanoRef` umožňuje přímé půjčení sériových bajtů bez dodatečného alokování paměti ani požadavků na zarovnání
- Čistě bezpečná implementace v Rustu bez jediného `unsafe`

## Ukázka použití

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Vytvoření monotónně nerostoucí posloupnosti posunů, např. poloh bloků SST nebo inverzní seznamy.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Náhodý přístup a dotaz na následovníka.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Hromadný náhodý přístup.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Vytvoření nulkopírovacího zobrazení přímo ze sériových bajtů.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Popis rozhraní

- `EliasFano`: Struktura pro kódování a dekódování spravující interní úložiště; poskytuje `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Nulkopírovací pouze-ke-čtení zobrazení založené na sériových bajtech nebo `EliasFano`; poskytuje `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Iterátor procházející všechny hodnoty v pořadí, implementující `Iterator` a `ExactSizeIterator`
- `Error`: Výčet chyb vracený při selhání kódování nebo ověření, implementující `Display` a `core::error::Error`
