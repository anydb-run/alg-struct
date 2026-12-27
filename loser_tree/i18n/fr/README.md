# loser_tree

Bibliothèque d'arbre de perdants à tableau plat, conçue pour la fusion-compression des moteurs de stockage et le tri externe des bases de données, implémentée intégralement en Rust sécurisé et compatible `no_std`, sans aucune dépendance externe.

Contrairement au tas binaire traditionnel, où chaque extraction nécessite jusqu'à deux fois le logarithme du nombre d'éléments en comparaisons, l'arbre de perdants réduit ce nombre à `ceil(log2(k))` par étape. En cas d'égalité entre les clés, il établit une victoire stable en classant par ordre croissant des numéros de flux, ce qui correspond naturellement aux priorités hiérarchiques des LSM et aux fusions stables SQL.

## Fonctionnalités

- Disposition en tableau plat et contigu : ne maintient qu'un seul tableau d'index des perdants de taille exponentielle, offrant une excellente localité de cache.
- Sémantique de victoire stable : en cas d'égalité entre les clés, le flux d'entrée portant le plus petit numéro est toujours prioritaire pour la sortie.
- Remplacement sans copie supplémentaire : `replace_winner` effectue à la fois l'extraction et le remplissage au cours d'une seule relecture.
- Aucun `unsafe` ni dépendance, compatible `no_std` avec `alloc`.

## Exemple d'utilisation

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

## Description des interfaces

- `LoserTree::with_ord` : construit un arbre de perdants min-heap basé sur `Ord`.
- `LoserTree::new` : construit un arbre de perdants à partir d'une fonction de comparaison personnalisée.
- `peek_winner`, `replace_winner`, `pop_winner` : permettent respectivement de consulter, remplacer et extraire le gagnant actuel.
- `stream_len`, `is_empty` : permettent de vérifier le nombre de flux d'entrée et leur état d'épuisement.
