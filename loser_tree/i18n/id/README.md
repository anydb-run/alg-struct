# loser_tree

Pustaka loser tree berbasis array datar untuk penggabungan dan kompresi pada mesin penyimpanan serta pengurutan eksternal basis data, diimplementasikan sepenuhnya dengan Rust yang aman dan mendukung `no_std`, tanpa dependensi eksternal.

Dibandingkan dengan heap biner tradisional yang memerlukan hingga dua kali logaritma perbandingan setiap kali mengeluarkan elemen, loser tree menekan jumlah perbandingan setiap langkah menjadi `ceil(log2(k))`. Saat kunci sama, pohon ini secara stabil menentukan pemenang berdasarkan urutan naik nomor aliran, sehingga secara alami cocok untuk prioritas tingkatan LSM dan penggabungan stabil SQL.

## Fitur

- Tata letak array datar berkesinambungan: hanya memelihara satu array indeks loser berukuran pangkat dua, sehingga memiliki lokalitas cache yang sangat baik
- Semantik penentuan pemenang yang stabil: dalam kasus kunci yang sama, aliran masuk dengan nomor lebih kecil selalu diprioritaskan untuk mengeluarkan elemen
- Penggantian tanpa salinan tambahan: `replace_winner` menyelesaikan pengeluaran dan pengisian kembali dalam satu putaran pemutaran ulang
- Nol `unsafe` dan nol dependensi, mendukung `no_std` ditambah `alloc`

## Contoh penggunaan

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

## Deskripsi antarmuka

- `LoserTree::with_ord`: membangun loser tree min-heap berdasarkan `Ord`
- `LoserTree::new`: membangun loser tree berdasarkan fungsi perbandingan kustom
- `peek_winner`, `replace_winner`, `pop_winner`: melihat, mengganti, dan mengeluarkan pemenang saat ini
- `stream_len`, `is_empty`: memeriksa jumlah aliran masuk dan status kosongnya
