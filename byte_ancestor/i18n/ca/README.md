# Índex de prefixos de bytes

`PrefixIndex` crea instantànies immutables per a taules de rutes i de subscripcions amb moltes lectures i poques escriptures. Col·loca les branques adjacents en intervals de nodes contigus i conserva una única còpia dels camins comuns. Les consultes coincideixen seguint un únic camí, sense reservar memòria ni dependre de la codificació de caràcters.

## Ús

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` retorna, de menor a major longitud, la quantitat de bytes del prefix i una referència al valor. Les taules de rutes filtren primer les entrades caducades i després prenen l’últim element. Les subscripcions conserven totes les coincidències. Un prefix buit coincideix amb qualsevol clau; si hi ha prefixos repetits, es pren l’últim valor, i diversos subscriptors amb el mateix prefix s’han d’agrupar primer.

Durant la construcció, els elements s’ordenen de manera estable per bytes i després s’agrupen segons el prefix comú. Quan una consulta arriba a un node d’una sola branca o que cobreix tots els primers bytes, es localitza directament; en els altres nodes s’utilitza cerca binària i després es compara tota l’etiqueta. El nombre de branques està limitat pel rang de valors d’un byte, i el temps d’execució augmenta linealment amb la longitud de la clau consultada. Les actualitzacions requereixen reconstruir la instantània; durant el canvi, cal reservar memòria simultàniament per als índexs nou i vell i per al búfer de construcció.
