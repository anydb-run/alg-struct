# vec_dist

Pustaka operator vektorisasi rentas platform untuk carian vektor dan pengiraan jarak pangkalan data, dilaksanakan sepenuhnya dalam Rust selamat dan menyokong `no_std`. Dengan bantuan [fearless_simd](https://crates.io/crates/fearless_simd), ia mempercepatkan fungsi teras jarak untuk titik apung dan hirisan bait little-endian tanpa salinan, serta menyediakan transformasi Walsh-Hadamard pantas tanpa matriks dan penganggar kuantisasi binari satu bit.

## Ciri-ciri

- Fungsi teras jarak: meliputi jarak Manhattan, jarak Euclid kuasa dua, jarak Euclid, hasil darab terkedalam, jarak kosinus dan norma kedua, di samping menyediakan versi tanpa salinan yang membaca terus hirisan bait little-endian
- Putaran ortogon tanpa matriks: `fwht_in_place` menggunakan operasi kupu-kupu tervektor untuk melengkapkan transformasi Walsh-Hadamard pantas ternormal secara setempat
- Kuantisasi binari satu bit: `BinaryQuantizer` dan `BinaryCode` menggabungkan pembalikan tanda deterministik dengan putaran ortogon untuk memampatkan vektor berdimensi tinggi, serta menyediakan penganggar tidak pincang bagi hasil darab terkedalam dan jarak Euclid kuasa dua
- Implementasi tanpa `unsafe`, menyokong `no_std` ditambah `alloc`

## Demonstrasi penggunaan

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

  // Penganggar kuantisasi binari satu bit berasaskan putaran ortogon tanpa matriks.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Penerangan antara muka

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: fungsi jarak vektor hirisan
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: fungsi jarak tanpa salinan untuk hirisan bait mentah little-endian
- `fwht_in_place`: transformasi Walsh-Hadamard pantas ternormal secara setempat
- `BinaryQuantizer` dan `BinaryCode`: antara muka pengekodan dan penganggaran kuantisasi satu bit
- `Error`: enumerasi ralat untuk dimensi tidak sepadan, panjang bait tidak sah dan vektor kosong
