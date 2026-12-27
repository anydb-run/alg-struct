# ptr_mph

Biblioteka minimalnego haszowania doskonałego PtrHash przeznaczona dla statycznych zbiorów unikalnych kluczy, obsługująca `no_std` oraz widoki zerokopiowe (zero-copy borrowing), wykorzystująca kompresję remapowania przepełnień za pomocą [eliasfano](https://crates.io/crates/eliasfano), oferująca haszowanie kluczy bajtowych przez [ihash](https://crates.io/crates/ihash) oraz przyspieszająca masowe mieszanie haszy i obliczanie wartości prowadzących dzięki [fearless_simd](https://crates.io/crates/fearless_simd).

Przeznaczona do scenariuszy wymagających niskiego zużycia pamięci i stałoczasowego wyszukiwania, takich jak indeksy słownikowe, statyczne tablice routingu czy migawki klucz-wartość tylko do odczytu.

${ ./bench.md }

## Cechy

- Stosuje wartości prowadzące o stałej szerokości oraz strategię skośnego podziału na kubełki 60/30, umieszczając najpierw duże kubełki i łącząc to z ograniczonym wypieraniem kukułczym
- Sloty przepełnień są kodowane za pomocą [eliasfano](https://crates.io/crates/eliasfano) jako monotonicznie niemalejący ciąg, z obsługą zapytań przez zerokopiowe wypożyczanie
- Wykrywa zduplikowane hasze w czasie budowy i odrzuca dane wejściowe, zapobiegając cichym kolizjom
- Format serializacji zawiera magiczną liczbę i weryfikację wersji; na etapie dekodowania rygorystycznie walidowane są pola nagłówka, granice długości oraz dziedzina wartości remapowania
- Udostępnia `PtrMphRef`, który bezpośrednio wypożycza zserializowane bajty, bez dodatkowej alokacji pamięci i wymagań dotyczących wyrównania
- Implementacja w czysto bezpiecznym Rust, zero `unsafe`

## Przykład użycia

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Budowa tablicy minimalnego haszowania doskonałego na podstawie statycznego zbioru kluczy tekstowych.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Weryfikacja, że każdy klucz jednoznacznie mapuje się na slot z zakresu 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Indeksowanie zapytań za pomocą masowego mieszania SIMD.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Bezpośrednie tworzenie zerokopiowego widoku z zserializowanych bajtów.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Opis interfejsu

- `PtrMph`: tablica minimalnego haszowania doskonałego posiadająca własny magazyn, udostępniająca `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: zerokopiowy widok tylko do odczytu oparty na zserializowanych bajtach lub `PtrMph`, udostępniający `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: wyliczenie błędów zwracane przy niepowodzeniu budowy i dekodowania, implementujące `Display` oraz `core::error::Error`
