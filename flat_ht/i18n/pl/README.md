# flat_ht

Biblioteka wektorowych, płaskich tablic haszujących przeznaczona dla operatorów dołączania haszującego, agregacji haszującej i deduplikacji w bazach danych; czysta, bezpieczna implementacja w Rust z obsługą `no_std`. Dzięki [fearless_simd](https://crates.io/crates/fearless_simd) jednorazowo dopasowuje równolegle 16 bajtów kontrolnych, a połączenie 7-bitowych sygnatur z maksymalnym współczynnikiem obciążenia 87,5% zwiększa gęstość trafień pamięci podręcznej.

## Funkcje

- Wektorowa grupa kontrolna 16 slotów: `match_byte` równolegle filtruje bajty kontrolne, umożliwiając wyeliminowanie większości nieprawidłowych próbek po jednym odczycie linii pamięci podręcznej
- `FlatMultiMap`: wbudowana, zagnieżdżona lista połączona wierszy, śledząca obciążenie w poszczególnych slotach haszujących; skrzywienie powtarzających się kluczy nie powoduje niepotrzebnych powiększeń, a przekroczenie limitu 32-bitowego indeksu zwraca jawny błąd
- `FlatGroupTable`: przydziela ciągłe, zwarte numery grup dla agregacji haszującej i deduplikacji; dane kluczy pozostają w zewnętrznych buforach kolumnowych lub puli pamięci bez konieczności kopiowania
- Implementacja bez `unsafe`, z obsługą `no_std` oraz `alloc`

## Przykład użycia

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Wielowartościowe mapowanie po stronie budowania dołączania haszującego, obsługujące powtarzające się klucze i wiersze z wartościami null.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tablica ciągłych numerów grup dla agregacji haszującej i deduplikacji.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Opis interfejsu

- `FlatMultiMap` i `ChainIter`: tablica haszująca z wielowartościową listą połączoną wierszy oraz iteratory łańcuchowe; oferuje `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tablica haszująca z zwartymi numerami grup; oferuje `find`, `find_or_insert`, `clear`
- `match_byte`: funkcja wektorowego dopasowania 16-bajtowej grupy kontrolnej
- `Error`: wyliczenie błędów dla przekroczenia limitu indeksu
