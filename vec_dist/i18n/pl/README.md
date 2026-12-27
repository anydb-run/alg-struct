# vec_dist

Wieloplatformowa biblioteka wektorowych operatorów obliczeniowych do wyszukiwania wektorowego i obliczania odległości w bazach danych, zaimplementowana w czystym i bezpiecznym Rust, wspierająca `no_std`. Dzięki [fearless_simd](https://crates.io/crates/fearless_simd) przyspiesza jądra obliczeniowe odległości dla zmiennoprzecinkowych oraz bezkopiiowych wycinków bajtów w formacie little-endian, a także oferuje szybką transformatę Walsha-Adama bez macierzy oraz estymator kwantyzacji jednobitowej.

## Funkcje

- Jądra obliczeniowe odległości: obejmują odległość Manhattan, kwadrat odległości euklidesowej, odległość euklidesową, iloczyn skalarny, odległość kosinusową i normę euklidesową, a także udostępniają wersje bezkopiiowe umożliwiające bezpośrednie odczytywanie wycinków bajtów w formacie little-endian
- Rotacja ortogonalna bez macierzy: `fwht_in_place` wykorzystuje wektorowe operacje motylkowe do wykonania w miejscu znormalizowanej szybkiej transformaty Walsha-Adama
- Kwantyzacja jednobitowa: `BinaryQuantizer` i `BinaryCode` łączą deterministyczne odwracanie znaków z kompresją za pomocą rotacji ortogonalnych, aby skompresować wektory o wysokiej wymiarowości, zapewniając nieobciążone estymacje iloczynu skalarnego i kwadratu odległości euklidesowej
- Implementacja bez `unsafe`, wspierająca `no_std` wraz z `alloc`

## Przykład użycia

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Estymacja oparta na kwantyzacji jednobitowej z wykorzystaniem rotacji ortogonalnej bez macierzy.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Opis interfejsu

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funkcje obliczające odległość między wektorami w postaci wycinków
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funkcje obliczające odległość w trybie bezkopiiowym dla surowych wycinków bajtów w formacie little-endian
- `fwht_in_place`: znormalizowana szybka transformata Walsha-Adama wykonywana w miejscu
- `BinaryQuantizer` i `BinaryCode`: interfejsy kodowania i estymacji z kwantyzacją jednobitową
- `Error`: wyliczenie błędów obejmujące niedopasowanie wymiarów, nieprawidłową długość bajtów oraz pusty wektor
