# loser_tree

Pustaka pokok kalah tatasusunan rata untuk penggabungan dan pemampatan enjin storan serta pengisihan luar pangkalan data, dilaksanakan sepenuhnya dalam Rust yang selamat dan menyokong `no_std`, tanpa sebarang kebergantungan luaran.

Berbanding timbunan binari tradisional yang memerlukan sehingga dua kali ganda perbandingan logaritma bagi setiap pengeluaran, pokok kalah mengurangkan bilangan perbandingan setiap langkah kepada `ceil(log2(k))`, dan apabila kunci sama, ia menentukan pemenang secara stabil mengikut urutan menaik nombor aliran, sekali gus sememangnya serasi dengan keutamaan peringkat LSM dan penggabungan stabil SQL.

## Ciri-ciri

- Susun atur tatasusunan rata dan berterusan: hanya menyelenggara satu tatasusunan indeks kalah bersaiz kuasa dua, dengan kelestarian cache yang sangat baik
- Semantik penentuan pemenang yang stabil: dalam kes kunci yang sama, aliran input dengan nombor lebih kecil sentiasa diutamakan untuk pengeluaran
- Penggantian tanpa salinan tambahan: `replace_winner` melengkapkan pengeluaran dan pengisian semula dalam satu ulangan
- Tiada `unsafe` dan tiada kebergantungan, menyokong `no_std` bersama `alloc`

## Demonstrasi penggunaan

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

## Penerangan antara muka

- `LoserTree::with_ord`: membina pokok kalah minimum berdasarkan `Ord`
- `LoserTree::new`: membina pokok kalah berdasarkan fungsi perbandingan tersuai
- `peek_winner`, `replace_winner`, `pop_winner`: melihat, menggantikan dan mengeluarkan pemenang semasa
- `stream_len`, `is_empty`: menyemak bilangan aliran input dan status kehabisan
