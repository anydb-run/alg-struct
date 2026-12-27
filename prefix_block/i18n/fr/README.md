# prefix_block

Bibliothèque de codage-décodage de blocs ordonnés à préfixe incrémental et points de redémarrage déterministes, prenant en charge `no_std` et les vues empruntées sans copie.

Utilise [eliasfano](https://crates.io/crates/eliasfano) pour indexer compactement les décalages d'octets des points de redémarrage, utilise [fearless_simd](https://crates.io/crates/fearless_simd) pour calculer de manière vectorisée la longueur du préfixe commun entre clés adjacentes, adapté aux blocs de données SST et aux blocs de métadonnées d'objets compacts.

${ ./bench.md }

## Fonctionnalités

- Exige strictement que les clés écrites soient en ordre croissant par octet, rejette les clés en doublon ou désordonnées
- Stocke les clés complètes et les suffixes incrémentaux par préfixe à intervalles de redémarrage, combinant le codage d'entiers de longueur variable pour réduire le surcoût des préfixes répétés
- Utilise le codage Elias-Fano pour les décalages d'octets des points de redémarrage, le côté décodage localise par recherche dichotomique via une vue sans copie
- La partie finale comporte un nombre magique, une version, des drapeaux réservés et un contrôle de longueur ; renvoie une erreur pour les entrées tronquées, corrompues ou de disposition illégale sans déclencher de plantage
- `get` effectue une recherche sans allocation sur le tas et renvoie une tranche empruntée de valeurs, fournit un curseur bidirectionnel supportant le parcours ordonné et inversé
- Implémentation Rust entièrement sûre, zéro `unsafe`

## Démo d'utilisation

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Écriture de clés d'objets multi-locataires strictement croissantes en ordre par octet.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Validation sans copie et recherche ponctuelle.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Positionnement sur la première clé supérieure ou égale à la cible et parcours vers l'arrière.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Documentation de l'interface

- `DEFAULT_RESTART_INTERVAL` : constante d'intervalle de point de redémarrage par défaut
- `BlockBuilder` : constructeur de bloc, fournissant `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef` : vue en lecture seule sans copie basée sur les octets sérialisés, fournissant `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor` : curseur bidirectionnel, fournissant `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len` : calcule la longueur du préfixe commun maximal entre deux tranches d'octets à l'aide d'instructions vectorielles
- `Error` : énumération d'erreurs renvoyée lors d'un échec de construction ou de validation, implémentant `Display` et `core::error::Error`
