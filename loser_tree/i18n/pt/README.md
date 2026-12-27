# loser_tree

Uma biblioteca de árvore de perdedores com array plano, voltada para compactação por fusão em motores de armazenamento e ordenação externa em bancos de dados, implementada inteiramente em Rust seguro e compatível com `no_std`, sem dependências externas.

Em comparação com o heap binário tradicional, que exige até duas vezes o logaritmo do número de elementos em comparações a cada remoção, a árvore de perdedores reduz o número de comparações por etapa para `ceil(log2(k))` e, em caso de chaves iguais, define o vencedor de forma estável em ordem crescente pelo número do fluxo, o que se alinha naturalmente com a prioridade hierárquica do LSM e a fusão estável do SQL.

## Recursos

- Layout em array plano e contíguo: mantém apenas um array de índices de perdedores de tamanho exponencial, com excelente localidade de cache
- Semântica de desempate estável: em cenários com chaves iguais, o fluxo de entrada de número menor sempre tem prioridade na saída
- Substituição sem cópias adicionais: `replace_winner` conclui a remoção e o preenchimento dentro de uma única passagem
- Zero `unsafe` e zero dependências, compatível com `no_std` e `alloc`

## Exemplo de uso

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

## Documentação da interface

- `LoserTree::with_ord`: constrói uma árvore de perdedores min-heap com base em `Ord`
- `LoserTree::new`: constrói uma árvore de perdedores com base em uma função de comparação personalizada
- `peek_winner`, `replace_winner`, `pop_winner`: visualiza, substitui e remove o vencedor atual
- `stream_len`, `is_empty`: consulta a quantidade de fluxos de entrada e se eles foram esgotados
