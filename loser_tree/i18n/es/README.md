# loser_tree

Biblioteca de árbol de perdedores con arreglo plano para la compresión por fusión en motores de almacenamiento y la ordenación externa en bases de datos; implementación íntegramente en Rust seguro, compatible con `no_std`, sin dependencias externas.

En comparación con el montículo binario tradicional, que requiere hasta el doble de logaritmos de comparaciones en cada extracción, el árbol de perdedores reduce el número de comparaciones por paso a `ceil(log2(k))` y, cuando las claves son iguales, resuelve el empate de forma estable por orden ascendente del número de flujo, lo que se ajusta de manera natural a la prioridad por niveles de LSM y a la fusión estable de SQL.

## Características

- Disposición en arreglo plano y contiguo: solo se mantiene un único arreglo de índices del árbol de perdedores de tamaño exponencial, con excelente localidad de caché
- Semántica de desempate estable: en casos de claves iguales, el flujo de entrada con el número más bajo siempre tiene prioridad en la salida
- Sustitución sin copias adicionales: `replace_winner` completa la extracción y el reemplazo en un único reproceso
- Cero `unsafe` y cero dependencias; compatible con `no_std` más `alloc`

## Ejemplo de uso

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

## Descripción de la interfaz

- `LoserTree::with_ord`: construye un árbol de perdedores de mínimo basado en `Ord`
- `LoserTree::new`: construye un árbol de perdedores mediante una función de comparación personalizada
- `peek_winner`, `replace_winner` y `pop_winner`: consultan, reemplazan y extraen al ganador actual
- `stream_len` e `is_empty`: consultan el número de flujos de entrada y su estado de agotamiento
