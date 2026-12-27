# loser_tree

Biblioteka płaskiego drzewa przegranych opartego na tablicy dla kompresji przez scalanie w silnikach pamięci masowej oraz zewnętrznego sortowania w bazach danych — w pełni bezpieczna implementacja w Rust, z obsługą `no_std` i zerową liczbą zewnętrznych zależności.

W odróżnieniu od klasycznego kopca binarnego, w którym każde usunięcie elementu wymaga do 2·log₂(n) porównań, drzewo przegranych ogranicza liczbę porównań na każdym kroku do `ceil(log2(k))`, a przy równych kluczach rozstrzyga stabilnie na rzecz strumienia o mniejszym numerze — co naturalnie odpowiada priorytetom poziomów LSM oraz stabilnemu scalaniu w SQL.

## Funkcje

- Płaska, ciągła struktura tablicowa: utrzymywana jest wyłącznie jedna tablica indeksów przegranych o rozmiarze będącym potęgą dwójki, co zapewnia doskonałą lokalność pamięci podręcznej
- Semantyka stabilnego rozstrzygania: przy równych kluczach zawsze pierwszeństwo w wygenerowaniu ma strumień wejściowy o mniejszym numerze
- Zastępowanie bez dodatkowych kopii: `replace_winner` realizuje usunięcie elementu i uzupełnienie w ramach jednego przebiegu
- Zero `unsafe`, zero zależności; obsługa `no_std` w połączeniu z `alloc`

## Przykład użycia

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Opis interfejsu

- `LoserTree::with_ord`: tworzy drzewo przegranych (min-heap) na podstawie traitu `Ord`
- `LoserTree::new`: tworzy drzewo przegranych na podstawie niestandardowej funkcji porównującej
- `peek_winner`, `replace_winner`, `pop_winner`: odpowiednio podglądanie, zastępowanie i usuwanie bieżącego zwycięzcy
- `stream_len`, `is_empty`: zapytanie o liczbę strumieni wejściowych oraz o status ich wyczerpania
