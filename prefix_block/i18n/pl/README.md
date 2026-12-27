# prefix_block

Deterministyczna biblioteka kodowania i dekodowania uporządkowanych bloków z punktami restartu i przyrostkami prefiksów, obsługująca `no_std` oraz widoki pożyczane bez kopiowania danych.

Wykorzystuje [eliasfano](https://crates.io/crates/eliasfano) do kompaktowego indeksowania przesunięć bajtowych punktów restartu oraz [fearless_simd](https://crates.io/crates/fearless_simd) do wektorowego obliczania długości wspólnych prefiksów sąsiednich kluczy; odpowiednia dla bloków danych SST i kompaktowych bloków metadanych obiektów.

${ ./bench.md }

## Funkcjonalności

- Wymaga, aby zapisywane klucze rosły w porządku bajtowym; odrzuca klucze duplikujące się lub podane w nieprawidłowej kolejności
- W zależności od odstępu między punktami restartu przechowuje pełne klucze oraz przyrostki prefiksów, wykorzystując kodowanie liczb o zmiennej długości w celu zmniejszenia narzutu związanego z powtarzającymi się prefiksami
- Koduje przesunięcia bajtowe punktów restartu za pomocą kodowania Elias-Fano; strona dekodująca lokalizuje je za pomocą wyszukiwania binarnego na widoku bez kopiowania danych
- Na końcu znajduje się magiczna liczba, wersja, flagi rezerwowe oraz sprawdzanie długości; w przypadku ucięcia, uszkodzenia lub nieprawidłowego układu danych zwracany jest błąd, bez wywoływania awarii programu
- Funkcja `get` wykonuje wyszukiwanie bez alokacji na stercie i zwraca wyciąg pożyczanej wartości; udostępnia dwukierunkowy kursor umożliwiający przechodzenie w przód i w tył
- Czysto bezpieczna implementacja w Rust, bez użycia `unsafe`

## Przykład użycia

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Zapisywanie kluczy obiektów wielu najemców, ściśle rosnących w porządku bajtowym.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Weryfikacja bez kopiowania danych i wykonanie wyszukiwania punktowego.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokalizowanie pierwszego klucza większego lub równego celowi i przechodzenie dalej.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Opis interfejsu

- `DEFAULT_RESTART_INTERVAL`: stała określająca domyślny odstęp między punktami restartu
- `BlockBuilder`: kreator bloków, udostępniający metody `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: tylko do odczytu widok bez kopiowania danych, oparty na zserializowanych bajtach, udostępniający metody `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: dwukierunkowy kursor, udostępniający metody `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: oblicza za pomocą instrukcji wektorowych długość najdłuższego wspólnego prefiksu dwóch wyciągów bajtów
- `Error`: wyliczenie błędów zwracanych w przypadku niepowodzenia tworzenia lub weryfikacji; implementuje `Display` oraz `core::error::Error`
