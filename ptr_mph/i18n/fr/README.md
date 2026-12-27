# ptr_mph

Bibliothèque de hachage parfait minimal PtrHash destinée à des ensembles de clés statiques et uniques, compatible `no_std` et offrant des vues d'emprunt sans copie. Elle utilise [eliasfano](https://crates.io/crates/eliasfano) pour compresser les réaffectations en cas de dépassement, fournit le hachage des clés octet via [ihash](https://crates.io/crates/ihash) et accélère le mélange de hachage par lots ainsi que le calcul des valeurs de guidage grâce à [fearless_simd](https://crates.io/crates/fearless_simd).

Convient aux scénarios exigeant une faible consommation mémoire et un positionnement en temps constant, tels que les index de dictionnaires, les tables de routage statiques ou les instantanés de paires clé-valeur en lecture seule.

${ ./bench.md }

## Fonctionnalités

- Utilise des valeurs de guidage de largeur fixe et une stratégie de partitionnement biaisé 60/30, les grands compartiments étant placés en priorité, complétée par une éjection coccinelle bornée.
- Les emplacements de dépassement sont encodés via [eliasfano](https://crates.io/crates/eliasfano) sous forme de séquence non décroissante, permettant des requêtes par emprunt sans copie.
- Détection des hachages dupliqués durant la phase de construction et rejet des entrées en conflit, évitant ainsi les collisions silencieuses.
- Le format de sérialisation inclut un nombre magique et une vérification de version ; la phase de décodage valide rigoureusement les champs d'en-tête, les limites de longueur et les plages de valeurs de réaffectation.
- Fournit `PtrMphRef` pour emprunter directement les octets sérialisés, sans allocation mémoire supplémentaire ni contrainte d'alignement.
- Implémentation entièrement sûre en Rust, sans aucun `unsafe`.

## Exemple d'utilisation

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Construit une table de hachage parfait minimal à partir d'un ensemble de clés sous forme de chaînes statiques.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Vérifie que chaque clé est mappée de manière unique à un emplacement compris dans 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utilise le SIMD pour mélanger par lots les index des requêtes.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Crée une vue sans copie directement à partir des octets sérialisés.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Description des interfaces

- `PtrMph` : table de hachage parfait minimal détenant le stockage sous-jacent, offrant `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` et `as_ref`.
- `PtrMphRef` : vue en lecture seule sans copie basée sur des octets sérialisés ou un `PtrMph`, offrant `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` et `is_empty`.
- `Error` : énumération d'erreurs renvoyée en cas d'échec de la construction ou du décodage, implémentant `Display` et `core::error::Error`.
