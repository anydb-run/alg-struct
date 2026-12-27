# flat_ht

Pustaka jadual hash rata untuk pengesanan vektor bagi operator sambungan hash, pengagregatan hash dan penyingkiran penduaan dalam pangkalan data, dilaksanakan sepenuhnya dalam Rust yang selamat dan menyokong `no_std`. Dengan bantuan [fearless_simd](https://crates.io/crates/fearless_simd), ia memadankan 16 bait kawalan secara selari dalam satu operasi, menggabungkan cap jari 7 bit dengan faktor penggunaan maksimum 87.5% untuk meningkatkan kepadatan padanan cache.

## Ciri-ciri

- Kumpulan kawalan vektor 16 slot: `match_byte` menapis bait kawalan secara selari, membolehkan sebahagian besar pengesanan tidak sah disingkirkan dengan hanya satu bacaan baris cache
- `FlatMultiMap`: Senarai berantai baris terbenam terbina dalam, mengira penggunaan mengikut slot hash yang berbeza; kecondongan kunci berulang tidak akan mencetuskan pengembangan yang tidak perlu, dan ralat eksplisit dikembalikan jika had indeks 32 bit dilampaui
- `FlatGroupTable`: Memperuntukkan nombor kumpulan padat yang berterusan untuk pengagregatan hash dan penyingkiran penduaan, dengan data kunci kekal dalam lajur luaran atau penimbal kolam memori tanpa perlu disalin
- Pelaksanaan sifar `unsafe`, menyokong `no_std` ditambah `alloc`

## Demonstrasi penggunaan

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Pemetaan berbilang nilai untuk bahagian pembinaan sambungan hash, menyokong kunci berulang dan baris nilai kosong.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Jadual nombor kumpulan berterusan untuk pengagregatan hash dan penyingkiran penduaan.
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

## Penerangan antara muka

- `FlatMultiMap` dan `ChainIter`: Jadual hash senarai berantai baris berbilang nilai serta pengulang berantai, menyediakan `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: Jadual hash nombor kumpulan padat, menyediakan `find`, `find_or_insert`, `clear`
- `match_byte`: Fungsi padanan vektor untuk kumpulan kawalan 16 bait
- `Error`: Enum ralat bagi indeks melampaui had
