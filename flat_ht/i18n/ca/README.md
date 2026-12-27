# flat_ht

Biblioteca de taules de hash aplanades per a la detecció vectorial d'operadors de connexió per hash, agregació per hash i desduplicació en bases de dades, implementada íntegrament en Rust segur i compatible amb `no_std`. Gràcies a [fearless_simd](https://crates.io/crates/fearless_simd), permet emparellar paral·lelament 16 bytes de control alhora i, combinant empremtes de 7 bits amb un factor d'ocupació màxim del 87,5 %, augmenta la densitat d'encerts de memòria cau.

## Característiques

- Grup vectorial de 16 ranures: `match_byte` filtra paral·lelament els bytes de control i permet descartar la majoria de proves vàlides amb una única lectura de línia de memòria cau
- `FlatMultiMap`: inclou una llista encadenada de files integrada que compta la càrrega per diferents ranures de hash; la inclinació per claus repetides no desencadena ampliacions innecessàries i, si se supera el límit d'índex de 32 bits, retorna un error explícit
- `FlatGroupTable`: assigna números de grup continus i densos per a l'agregació per hash i la desduplicació, mentre que les dades de les claus es mantenen sense copiar en columnes externes o en búfers de piscines de memòria
- Implementació sense cap `unsafe`, compatible amb `no_std` i `alloc`

## Exemple d'ús

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapeig multivalor per a la construcció de connexions per hash, compatible amb claus repetides i files amb valors nuls.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Taula de números de grup continus per a l'agregació per hash i la desduplicació.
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

## Descripció de les interfícies

- `FlatMultiMap` i `ChainIter`: taula de hash amb llista encadenada de files multivalor i iterador encadenat; ofereixen `push_many`, `lookup`, `probe`, `probe_batch`, `clear` i `release`
- `FlatGroupTable`: taula de hash amb números de grup densos; ofereix `find`, `find_or_insert` i `clear`
- `match_byte`: funció de coincidència vectorial per a grups de control de 16 bytes
- `Error`: enumeració d'errors per superació del límit d'índex
