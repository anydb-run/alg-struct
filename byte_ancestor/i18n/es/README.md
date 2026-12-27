# Índice de prefijos de bytes

`PrefixIndex` construye instantáneas inmutables para tablas de enrutamiento y suscripciones de tipo lectura intensiva. Coloca las ramas adyacentes en intervalos de nodos contiguos y guarda una única copia de cada ruta común. Las consultas coinciden a lo largo de una sola ruta, sin asignar memoria ni depender de la codificación de caracteres.

## Uso

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` devuelve, de menor a mayor longitud, el número de bytes del prefijo y una referencia al valor. El enrutamiento primero filtra las entradas caducadas y luego toma el último elemento. Las suscripciones conservan todas las coincidencias. Un prefijo vacío coincide con cualquier clave; si hay prefijos duplicados, se toma el último valor, y los suscriptores que comparten el mismo prefijo deben agruparse previamente.

Durante la construcción, se ordena de forma estable por bytes y luego se agrupa por prefijos comunes. Al consultar, si se encuentra una rama única o un nodo que abarca todos los primeros bytes, se localiza directamente; en los demás nodos se emplea búsqueda binaria y luego se compara la etiqueta completa. El número de ramas está limitado por el rango de valores de un solo byte, y el tiempo de ejecución crece linealmente con la longitud de la clave de consulta. Las actualizaciones requieren reconstruir la instantánea; durante la transición, es necesario reservar memoria simultáneamente para los índices antiguo y nuevo, así como para el búfer de construcción.
