# loser_tree

Biblioteca de árbore de perdedores con array plano para a compresión por fusión en motores de almacenamento e a ordenación externa en bases de datos, implementada en Rust totalmente seguro e compatible con `no_std`, sen dependencias externas.

Frente ao montón binario tradicional, que require no máximo o dobre de comparacións logarítmicas por cada extracción, a árbore de perdedores reduce o número de comparacións por paso a `ceil(log2(k))` e, cando as claves son iguais, resolve os empates de forma estable segundo a orde ascendente dos identificadores de fluxo, o que se axusta de maneira natural á prioridade entre niveis LSM e á fusión estable en SQL.

## Características

- Disposición en array plano e contiguo: mantén un único array de índices de perdedores de tamaño potencia de dous, cunha excelente localidade de caché
- Semántica de desempate estable: nos casos de claves iguais, o fluxo de entrada cun identificador menor sempre se emite con prioridade
- Substitución sen copias adicionais: `replace_winner` completa a extracción e a reposición nun único recálculo
- Sen `unsafe` nin dependencias, compatible con `no_std` máis `alloc`

## Demostración de uso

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

## Descrición da API

- `LoserTree::with_ord`: constrúe unha árbore de perdedores de mínimo baseada en `Ord`
- `LoserTree::new`: constrúe unha árbore de perdedores mediante unha función de comparación personalizada
- `peek_winner`, `replace_winner` e `pop_winner`: consultar, substituír e extraer o gañador actual
- `stream_len` e `is_empty`: consultar o número de fluxos de entrada e o estado de esgotamento
