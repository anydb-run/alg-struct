# vec_dist

Pustaka operator vektorisasi lintas platform untuk pencarian vektor dan perhitungan jarak basis data, diimplementasikan sepenuhnya dengan Rust yang aman dan mendukung `no_std`. Memanfaatkan [fearless_simd](https://crates.io/crates/fearless_simd) untuk mempercepat fungsi inti jarak berbasis floating-point dan irisan byte little-endian tanpa salinan, serta menyediakan transformasi Walsh-Adama cepat tanpa matriks dan estimator kuantisasi biner satu bit.

## Fitur

- Fungsi inti jarak: mencakup jarak Manhattan, jarak Euclidean kuadrat, jarak Euclidean, produk dalam, jarak kosinus, dan norma-2, sekaligus menyediakan versi tanpa salinan yang langsung membaca irisan byte little-endian
- Rotasi ortogonal tanpa matriks: `fwht_in_place` menggunakan operasi kupu-kupu terminateks untuk menyelesaikan transformasi Walsh-Adama cepat yang dinormalisasi secara in-place
- Kuantisasi biner satu bit: `BinaryQuantizer` dan `BinaryCode` menggabungkan pembalikan tanda deterministik dengan rotasi ortogonal untuk mengompresi vektor berdimensi tinggi, serta menyediakan estimasi tak bias untuk produk dalam dan jarak Euclidean kuadrat
- Implementasi tanpa `unsafe`, mendukung `no_std` ditambah `alloc`

## Contoh penggunaan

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

  // Estimasi kuantisasi biner satu bit berbasis rotasi ortogonal tanpa matriks.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Deskripsi antarmuka

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: fungsi jarak untuk vektor irisan
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: fungsi jarak tanpa salinan untuk irisan byte mentah little-endian
- `fwht_in_place`: transformasi Walsh-Adama cepat yang dinormalisasi secara in-place
- `BinaryQuantizer` dan `BinaryCode`: antarmuka pengodean dan estimasi kuantisasi satu bit
- `Error`: enumerasi kesalahan untuk dimensi yang tidak cocok, panjang byte tidak valid, dan vektor kosong
