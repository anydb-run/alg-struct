# Indice des préfixes d'octets

`PrefixIndex` construit des instantanés immuables pour les tables de routage et d'abonnement, optimisées pour des lectures fréquentes et des écritures rares. Il place les branches adjacentes dans des intervalles de nœuds contigus et ne conserve qu'une seule copie des chemins communs. Les requêtes suivent un seul chemin pour la correspondance, sans allouer de mémoire ni dépendre de l'encodage des caractères.

## Utilisation

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` renvoie, du plus court au plus long, la longueur en octets du préfixe ainsi qu'une référence à la valeur. Pour le routage, les entrées expirées sont d'abord filtrées, puis le dernier élément est sélectionné. L'abonnement conserve toutes les correspondances. Un préfixe vide correspond à n'importe quelle clé ; en cas de préfixes dupliqués, seule la dernière valeur est retenue ; les abonnés partageant le même préfixe doivent d'abord être regroupés.

Lors de la construction, les éléments sont triés de manière stable par octet, puis regroupés par préfixe commun. Lors d'une requête, un nœud à branche unique ou couvrant tous les premiers octets permet une localisation directe ; pour les autres nœuds, une recherche binaire est effectuée, suivie d'une comparaison de l'étiquette entière. Le nombre de branches est limité par la plage de valeurs d'un seul octet, et le temps d'exécution croît linéairement avec la longueur de la clé recherchée. Les mises à jour nécessitent de reconstruire l'instantané ; pendant la commutation, il faut réserver de la mémoire simultanément pour les anciens et nouveaux index ainsi que pour le tampon de construction.
