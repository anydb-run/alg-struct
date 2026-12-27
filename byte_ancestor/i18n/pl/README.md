# Indeks prefiksów bajtowych

`PrefixIndex` tworzy niezmienne migawki dla tablic routowania i subskrypcji, w których odczyty wyraźnie przeważają nad zapisami. Sąsiednie gałęzie umieszcza w ciągłych przedziałach węzłów, a wspólne ścieżki przechowuje tylko raz. Zapytania dopasowują się wzdłuż jednej ścieżki, nie alokują pamięci i nie zależą od kodowania znaków.

## Użycie

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` zwraca od najkrótszego do najdłuższego prefiksu liczbę bajtów prefiksu oraz odwołanie do wartości. W routowaniu najpierw odfiltrowuje się nieaktualne wpisy, a następnie pobiera ostatni element. Subskrypcja zachowuje wszystkie dopasowania. Pusty prefiks pasuje do dowolnego klucza; w przypadku powtarzających się prefiksów pobierana jest ostatnia wartość, a wielu subskrybentów z tym samym prefiksem należy najpierw pogrupować.

Podczas tworzenia indeksu dane są stabilnie sortowane bajt po bajcie, a następnie grupowane według wspólnych prefiksów. W zapytaniu, gdy napotkany zostanie węzeł o pojedynczej gałęzi lub obejmujący wszystkie możliwe bajty początkowe, pozycja jest ustalana bezpośrednio; w pozostałych węzłach stosuje się wyszukiwanie binarne, a potem porównuje się pełną etykietę. Liczba gałęzi jest ograniczona zakresem wartości pojedynczego bajtu, a czas wykonania rośnie liniowo wraz z długością klucza zapytania. Aktualizacja wymaga ponownego utworzenia migawki; w okresie przełączania należy jednocześnie zarezerwować pamięć na nowy i stary indeks oraz bufor tworzenia.
