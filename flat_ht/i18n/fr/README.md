# flat_ht

Bibliothèque de table de hachage plate à détection vectorielle pour les opérateurs de jointure par hachage, d'agrégation par hachage et de déduplication sur base de données. Implémentation en Rust intégralement sûr, compatible `no_std`. Grâce à [fearless_simd](https://crates.io/crates/fearless_simd), elle compare en parallèle 16 octets de contrôle à la fois et associe une empreinte de 7 bits à un facteur de charge maximal de 87,5 % pour augmenter la densité des succès de cache.

## Fonctionnalités

- Groupes de contrôle vectoriels de 16 emplacements : `match_byte` filtre les octets de contrôle en parallèle ; une seule lecture de ligne de cache suffit à éliminer la grande majorité des détections invalides.
- `FlatMultiMap` : liste chaînée de lignes intégrée ; suit la charge par slot de hachage distinct ; une surconcentration de clés répétées ne déclenche pas d'expansion superflue ; tout dépassement de la limite d'index sur 32 bits renvoie une erreur explicite.
- `FlatGroupTable` : attribue des numéros de groupe continus et denses pour l'agrégation par hachage et la déduplication ; les données des clés restent dans des colonnes externes ou des tampons de pool mémoire, sans copie.
- Implémentation sans aucun `unsafe`, compatible `no_std` avec `alloc`.

## Exemple d'utilisation

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Table de correspondance multivaluée pour la phase de construction d'une jointure par hachage, gérant les clés répétées et les lignes nulles.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Table de numéros de groupe continus pour l'agrégation par hachage et la déduplication.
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

## Description des interfaces

- `FlatMultiMap` et `ChainIter` : table de hachage multivaluée basée sur liste chaînée de lignes et itérateur chaîné ; fournit `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`.
- `FlatGroupTable` : table de hachage à numéros de groupe denses ; fournit `find`, `find_or_insert`, `clear`.
- `match_byte` : fonction de correspondance vectorielle pour un groupe de contrôle de 16 octets.
- `Error` : énumération d'erreur en cas de dépassement de l'index.
