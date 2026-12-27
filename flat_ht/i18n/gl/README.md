# flat_ht

Biblioteca de táboas de hash planas con detección vectorial para operadores de conexión por hash, agregación por hash e eliminación de duplicados en bases de datos, implementada integramente en Rust seguro e compatible con `no_std`. Mediante [fearless_simd](https://crates.io/crates/fearless_simd), permite comparar en paralelo 16 bytes de control á vez e aumenta a densidade de acertos de caché combinando identificadores de 7 bits cun factor de carga máximo do 87,5 %.

## Características

- Grupos de control vectoriais de 16 ranuras: `match_byte` filtra en paralelo os bytes de control, permitindo descartar a maioría das sondaxes inválidas cunha única lectura de liña de caché
- `FlatMultiMap`: inclúe unha lista encadeada de filas incorporada que contabiliza a carga por diferentes ranuras de hash; a inclinación causada por claves repetidas non desencadea ampliacións innecesarias e, se se supera o límite de índice de 32 bits, devolve un erro explícito
- `FlatGroupTable`: asigna números de grupo continuos e densos para a agregación por hash e a eliminación de duplicados, mentres os datos das claves permanecen en columnas externas ou en búferes de memoria sen necesidade de copialos
- Implementación sen ningún `unsafe`, compatible con `no_std` e `alloc`

## Exemplo de uso

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapeo multivalorado no extremo de construción da conexión por hash, compatible con claves repetidas e filas con valores nulos.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Táboa de números de grupo continuos para a agregación por hash e a eliminación de duplicados.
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

## Descrición das interfaces

- `FlatMultiMap` e `ChainIter`: táboa de hash con lista encadeada de filas multivaloradas e iterador encadeado, que ofrece `push_many`, `lookup`, `probe`, `probe_batch`, `clear` e `release`
- `FlatGroupTable`: táboa de hash con números de grupo densos, que ofrece `find`, `find_or_insert` e `clear`
- `match_byte`: función de comparación vectorial de grupos de control de 16 bytes
- `Error`: enumeración de erros por superación do límite de índice
