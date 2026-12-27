# Índice de prefixos de bytes

`PrefixIndex` constrói instantâneos imutáveis para tabelas de roteamento e de assinatura com predominância de leituras. Agrupa ramos adjacentes em intervalos contíguos de nós, mantendo apenas uma cópia dos caminhos comuns. A consulta percorre um único caminho para a correspondência, sem alocação de memória nem dependência de codificação de caracteres.

## Uso

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` retorna, do mais curto ao mais longo, o número de bytes do prefixo e a referência ao valor. O roteamento primeiro filtra as entradas inválidas e em seguida seleciona a última. A assinatura mantém todas as correspondências. Prefixo vazio corresponde a qualquer chave; prefixos duplicados adotam o último valor; múltiplos assinantes com o mesmo prefixo devem ser agrupados previamente.

Durante a construção, a ordenação por byte é estável, seguida de agrupamento por prefixo comum. Na consulta, ao encontrar um nó de ramo único ou que cubra todos os bytes iniciais, a localização é direta; nos demais nós, emprega-se busca binária e, em seguida, compara-se o rótulo integral. O número de ramos é limitado pelo intervalo de valores de um byte, e o tempo de execução cresce linearmente com o comprimento da chave consultada. Atualizações exigem reconstrução do instantâneo; durante a transição, é necessário reservar memória simultaneamente para os índices antigo e novo, bem como para o buffer de construção.
