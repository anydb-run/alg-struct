# eliasfano

Bibliothèque compacte de codage/décodage Elias-Fano pour les séquences monotones non décroissantes de `u64`, compatible `no_std` et prenant en charge les vues par emprunt sans copie, avec accélération du partitionnement et de la restauration groupés des bits de poids faible et fort via [fearless_simd](https://crates.io/crates/fearless_simd).

Adaptée aux séquences d'entiers ordonnés sensibles à l'espace, telles que les index de décalage des blocs SST ou les listes inversées.

${ ./bench.md }

## Fonctionnalités

- Stockage combinant un tableau compact de bits de poids faible et une carte de bits unaire pour les bits de poids fort, avec une utilisation de l'espace proche de la borne inférieure issue de la théorie de l'information
- Index `select1` échantillonnés périodiquement, permettant des lectures aléatoires en temps constant et des recherches rapides du successeur
- Format de sérialisation doté d'un nombre magique et d'une vérification de version ; la phase de décodage valide rigoureusement la longueur, les bits de remplissage, les index d'échantillonnage, les limites de dépassement et la monotonie
- Fournit `EliasFanoRef` pour emprunter directement les octets sérialisés, sans allocation mémoire supplémentaire ni contrainte d'alignement
- Implémentation entièrement sûre en Rust, sans aucun `unsafe`

## Exemple d'utilisation

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construire une séquence de décalages monotone non décroissante, par exemple les positions des blocs SST ou une liste inversée.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Lecture aléatoire et recherche du successeur.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Lecture aléatoire groupée.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construire directement une vue sans copie à partir des octets sérialisés.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Description des interfaces

- `EliasFano` : structure de codage/décodage détenant le stockage sous-jacent, offrant `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` et `bits_per_entry`
- `EliasFanoRef` : vue en lecture seule sans copie basée sur des octets sérialisés ou sur un `EliasFano`, offrant `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` et `max_val`
- `Iter` : itérateur parcourant toutes les valeurs dans l'ordre, implémentant `Iterator` et `ExactSizeIterator`
- `Error` : énumération d'erreurs renvoyée en cas d'échec du codage ou de la validation, implémentant `Display` et `core::error::Error`
