# eliasfano

Biblioteca compacta de codificação e decodificação Elias-Fano para sequências monotônicas não decrescentes de `u64`, compatível com `no_std` e com visualizações de empréstimo sem cópia, além de acelerar a separação e a restauração em lote dos bits de ordem superior e inferior por meio do [fearless_simd](https://crates.io/crates/fearless_simd).

Adequada para cenários de sequências de inteiros ordenadas e sensíveis ao espaço, como índices de deslocamento de blocos SST e listas invertidas.

${ ./bench.md }

## Recursos

- Armazenamento combinado de um array compacto de bits de ordem inferior e um bitmap de bits de ordem superior codificado em unário, com uso de espaço próximo ao limite inferior da teoria da informação
- Índice `select1` amostrado periodicamente, permitindo leitura aleatória em tempo constante e consultas rápidas ao sucessor
- Formato de serialização com número mágico e verificação de versão; durante a decodificação, são rigorosamente validados o comprimento, os bits de preenchimento, o índice de amostragem, os limites de overflow e a monotonicidade
- Fornece `EliasFanoRef` para emprestar diretamente os bytes serializados, sem necessidade de alocação adicional de memória ou requisitos de alinhamento
- Implementação puramente segura em Rust, com zero `unsafe`

## Demonstração de uso

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construa uma sequência de deslocamentos monotônica não decrescente, como posições de blocos SST ou listas invertidas.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Leituras aleatórias e consultas ao sucessor.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Leituras aleatórias em lote.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construa uma visualização sem cópia diretamente a partir dos bytes serializados.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Descrição da interface

- `EliasFano`: Estrutura de codificação e decodificação que detém o armazenamento subjacente e oferece `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` e `bits_per_entry`
- `EliasFanoRef`: Visualização de somente leitura sem cópia baseada em bytes serializados ou em `EliasFano`, que oferece `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` e `max_val`
- `Iter`: Iterador que percorre todos os valores em ordem e implementa `Iterator` e `ExactSizeIterator`
- `Error`: Enumeração de erros retornada em caso de falha na codificação ou na verificação, que implementa `Display` e `core::error::Error`
