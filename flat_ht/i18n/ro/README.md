# flat_ht

O bibliotecă de tabele hash plate cu detecție vectorială, destinată operatorilor de join pe hash, agregare pe hash și deduplicare în baze de date; implementare integrală în Rust sigur și compatibilă cu `no_std`. Prin intermediul [fearless_simd](https://crates.io/crates/fearless_simd), pot fi potrivite în paralel 16 octeți de control dintr-o singură operație, iar combinarea amprentelor de 7 biți cu o densitate maximă de încărcare de 87,5% crește densitatea acoperirii cache-ului.

## Caracteristici

- Grupuri vectoriale de control pe 16 sloturi: `match_byte` filtrează în paralel octeții de control, permițând eliminarea majorității căutărilor invalide prin o singură citire de linie de cache.
- `FlatMultiMap`: include o listă înlănțuită de rânduri încorporată; încărcarea este urmărită pe sloturi hash distincte, iar dezechilibrele cauzate de chei duplicate nu declanșează realocări inutile; depășirea limitei de indexare pe 32 de biți returnează o eroare explicită.
- `FlatGroupTable`: atribuie numere de grup continue și dense pentru agregarea pe hash și deduplicare; datele cheilor rămân în buffer-e de coloane externe sau în pool-uri de memorie, fără a necesita copiere.
- Implementare fără `unsafe`, compatibilă cu `no_std` plus `alloc`.

## Exemplu de utilizare

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapare multivaloare pentru partea de construire a unui join pe hash, cu suport pentru chei duplicate și rânduri cu valori nule.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabel cu numere de grup continue pentru agregare pe hash și deduplicare.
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

## Descrierea interfețelor

- `FlatMultiMap` și `ChainIter`: tabel hash cu listă înlănțuită de rânduri multivaloare și iterator înlănțuit; oferă `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`.
- `FlatGroupTable`: tabel hash cu numere de grup dense; oferă `find`, `find_or_insert`, `clear`.
- `match_byte`: funcție de potrivire vectorială pentru grupuri de control de 16 octeți.
- `Error`: enumerare pentru erorile de depășire a limitei de indexare.
