# flat_ht

Biblioteca de tablas hash planas con detección vectorial para los operadores de unión hash, agregación hash y desduplicación en bases de datos, implementada íntegramente en Rust seguro y compatible con `no_std`. Mediante [fearless_simd](https://crates.io/crates/fearless_simd), permite emparejar en paralelo 16 bytes de control a la vez y, combinando huellas de 7 bits con un factor de carga máximo del 87.5 %, mejora la densidad de aciertos en caché.

## Características

- Grupo de control vectorial de 16 ranuras: `match_byte` filtra en paralelo los bytes de control, lo que permite descartar la mayoría de las búsquedas inválidas con una sola lectura de línea de caché
- `FlatMultiMap`: lista enlazada de filas integrada que contabiliza la carga por ranuras hash individuales; la sobrecarga de claves duplicadas no desencadena ampliaciones innecesarias y, si se supera el límite de índice de 32 bits, se devuelve un error explícito
- `FlatGroupTable`: asigna números de grupo continuos y densos para la agregación hash y la desduplicación, de modo que los datos de las claves permanecen en búferes de columnas externas o de memoria sin necesidad de copiarlos
- Implementación sin `unsafe`, compatible con `no_std` y `alloc`

## Ejemplo de uso

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapeo multivalorado para el lado de construcción de la unión hash; admite claves duplicadas y filas nulas.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabla de números de grupo continuos para la agregación hash y la desduplicación.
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

## Descripción de la interfaz

- `FlatMultiMap` y `ChainIter`: tabla hash con lista enlazada de filas multivaloradas e iterador encadenado; ofrece `push_many`, `lookup`, `probe`, `probe_batch`, `clear` y `release`
- `FlatGroupTable`: tabla hash de números de grupo densos; ofrece `find`, `find_or_insert` y `clear`
- `match_byte`: función de coincidencia vectorial para grupos de control de 16 bytes
- `Error`: enumeración de errores por desbordamiento del límite de índice
